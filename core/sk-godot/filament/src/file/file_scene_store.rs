use crate::api::{SceneFolder, SceneStore};
use crate::file::FileSceneFolder;
use crate::model::{ImagePixels, PixelLayout, SceneSource, SceneStoreError};
use png::{BitDepth, ColorType, Compression, Encoder, EncodingError};
use std::cmp::Reverse;
use std::error::Error;
use std::fs::{self, File, TryLockError};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{self, BufWriter, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::SystemTime;
use tempfile::{Builder, NamedTempFile};

pub(crate) struct FileSceneStore {
    root: PathBuf,
}

impl FileSceneStore {
    pub(crate) fn new(root: PathBuf) -> Self {
        Self { root }
    }

    fn build_write_error(path: &Path, source: impl Error + Send + Sync + 'static) -> SceneStoreError {
        SceneStoreError::Write {
            path: path.to_path_buf(),
            source: Box::new(source),
        }
    }

    fn build_clean_error(path: &Path, source: io::Error) -> SceneStoreError {
        SceneStoreError::Clean {
            path: path.to_path_buf(),
            source: Box::new(source),
        }
    }

    fn lock_scenes(scenes: &Path) -> io::Result<File> {
        fs::create_dir_all(scenes)?;
        let lock = File::create(scenes.join(Self::LOCK_FILE))?;
        lock.lock()?;
        Ok(lock)
    }

    fn create_scene_folder(scenes: &Path) -> io::Result<FileSceneFolder> {
        let _scenes_lock = Self::lock_scenes(scenes)?;
        let folder = Builder::new()
            .prefix(Self::SCENE_PREFIX)
            .tempdir_in(scenes)?;
        let lock = File::create(folder.path().join(Self::LOCK_FILE))?;
        lock.lock()?;
        Ok(FileSceneFolder::new(lock, folder))
    }

    fn is_scene_used(folder: &Path) -> io::Result<bool> {
        let lock = match File::open(folder.join(Self::LOCK_FILE)) {
            Ok(lock) => lock,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(false),
            Err(error) => return Err(error),
        };
        match lock.try_lock() {
            Ok(()) => Ok(false),
            Err(TryLockError::WouldBlock) => Ok(true),
            Err(TryLockError::Error(error)) => Err(error),
        }
    }

    fn ignore_missing(removal: io::Result<()>) -> io::Result<()> {
        match removal {
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            result => result,
        }
    }

    fn remove_unused_scenes(scenes: &Path) -> io::Result<()> {
        let _scenes_lock = Self::lock_scenes(scenes)?;
        for entry in fs::read_dir(scenes)? {
            let entry = entry?;
            let name = entry.file_name();
            if !name.to_string_lossy().starts_with(Self::SCENE_PREFIX) {
                continue;
            }
            if !Self::is_scene_used(&entry.path())? {
                Self::ignore_missing(fs::remove_dir_all(entry.path()))?;
            }
        }
        Ok(())
    }

    fn remove_oldest_files(folder: &Path) -> io::Result<()> {
        if !folder.is_dir() {
            return Ok(());
        }
        let mut files = Vec::new();
        for entry in fs::read_dir(folder)? {
            let entry = entry?;
            let metadata = entry.metadata()?;
            files.push(CachedFile {
                path: entry.path(),
                bytes: metadata.len(),
                modified: metadata.modified()?,
            });
        }
        files.sort_by_key(|file| Reverse(file.modified));
        let mut kept_bytes = 0;
        for file in files {
            kept_bytes += file.bytes;
            if kept_bytes > Self::MAX_CACHE_BYTES {
                Self::ignore_missing(fs::remove_file(&file.path))?;
            }
        }
        Ok(())
    }

    fn check_cancelled(cancel: &AtomicBool) -> Result<(), SceneStoreError> {
        if cancel.load(Ordering::Relaxed) {
            return Err(SceneStoreError::Cancelled);
        }
        Ok(())
    }

    fn create_parent(path: &Path) -> Result<(), SceneStoreError> {
        let parent = path.parent().unwrap_or(Path::new(""));
        fs::create_dir_all(parent).map_err(|error| Self::build_write_error(parent, error))
    }

    fn copy_file(origin: &Path, target: &Path) -> Result<(), SceneStoreError> {
        Self::create_parent(target)?;
        fs::copy(origin, target).map_err(|error| SceneStoreError::Copy {
            path: origin.to_path_buf(),
            source: Box::new(error),
        })?;
        Ok(())
    }

    fn encode_image(image: &ImagePixels, output: impl Write) -> Result<(), EncodingError> {
        let mut encoder = Encoder::new(output, image.width, image.height);
        encoder.set_color(match image.layout {
            PixelLayout::Gray => ColorType::Grayscale,
            PixelLayout::GrayAlpha => ColorType::GrayscaleAlpha,
            PixelLayout::Rgb => ColorType::Rgb,
            PixelLayout::Rgba => ColorType::Rgba,
        });
        encoder.set_depth(BitDepth::Eight);
        encoder.set_compression(Compression::Fast);
        let mut writer = encoder.write_header()?;
        writer.write_image_data(&image.bytes)?;
        writer.finish()
    }

    fn save_image(image: &ImagePixels, cached: &Path) -> Result<(), SceneStoreError> {
        Self::create_parent(cached)?;
        let folder = cached.parent().unwrap_or(Path::new(""));
        let build_io_error = |error: io::Error| Self::build_write_error(cached, error);
        let mut file = NamedTempFile::new_in(folder).map_err(build_io_error)?;
        let mut output = BufWriter::new(file.as_file_mut());
        Self::encode_image(image, &mut output)
            .map_err(|error| Self::build_write_error(cached, error))?;
        output.flush().map_err(build_io_error)?;
        drop(output);
        file.persist(cached)
            .map_err(|error| Self::build_write_error(cached, error.error))?;
        Ok(())
    }

    fn write_image(&self, image: &ImagePixels, target: &Path) -> Result<(), SceneStoreError> {
        let mut hasher = DefaultHasher::new();
        image.hash(&mut hasher);
        let name = format!("{:016x}.png", hasher.finish());
        let cached = self.root.join("images").join(name);
        if !cached.is_file() {
            Self::save_image(image, &cached)?;
        }
        Self::copy_file(&cached, target)
    }

    const LOCK_FILE: &str = ".lock";
    const MAX_CACHE_BYTES: u64 = 256 * 1024 * 1024;
    const SCENE_PREFIX: &str = "scene-";
}

impl SceneStore for FileSceneStore {
    fn write_scene(
        &self,
        source: &SceneSource,
        cancel: &AtomicBool,
    ) -> Result<Box<dyn SceneFolder>, SceneStoreError> {
        let scenes = self.root.join("scenes");
        let folder = Self::create_scene_folder(&scenes)
            .map_err(|error| Self::build_write_error(&scenes, error))?;
        for image in &source.images {
            Self::check_cancelled(cancel)?;
            self.write_image(&image.pixels, &folder.as_path().join(&image.name))?;
        }
        for file in &source.files {
            Self::check_cancelled(cancel)?;
            let target = folder.as_path().join(&file.name);
            Self::create_parent(&target)?;
            fs::write(&target, &file.content)
                .map_err(|error| Self::build_write_error(&target, error))?;
        }
        for copy in &source.copies {
            Self::check_cancelled(cancel)?;
            Self::copy_file(&copy.origin, &folder.as_path().join(&copy.name))?;
        }
        let manifest = folder.as_path().join("manifest.json");
        fs::write(&manifest, &source.manifest)
            .map_err(|error| Self::build_write_error(&manifest, error))?;
        Ok(Box::new(folder))
    }

    fn resolve_material_cache(&self) -> PathBuf {
        self.root.join("materials")
    }

    fn remove_unused_files(&self) -> Result<(), SceneStoreError> {
        let scenes = self.root.join("scenes");
        Self::remove_unused_scenes(&scenes)
            .map_err(|error| Self::build_clean_error(&scenes, error))?;
        for folder in [self.root.join("images"), self.resolve_material_cache()] {
            Self::remove_oldest_files(&folder)
                .map_err(|error| Self::build_clean_error(&folder, error))?;
        }
        Ok(())
    }
}

struct CachedFile {
    path: PathBuf,
    bytes: u64,
    modified: SystemTime,
}
