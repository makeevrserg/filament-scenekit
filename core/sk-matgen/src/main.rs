use sk_matgen::{generate_full, Options};
use std::path::{Path, PathBuf};
use std::process::Command;

struct Args {
    manifest: PathBuf,
    out_dir: PathBuf,
    matc: PathBuf,
    preset: Option<String>,
    extra: Vec<String>,
}

fn usage() -> ! {
    eprintln!("usage: sk-matgen <manifest.json> <outDir> [--compile desktop|desktop-mobile|ios|android|validate] [--matc <path>] [--matc-arg <arg>]...");
    std::process::exit(2);
}

fn parse() -> Args {
    let home = std::env::var("HOME").unwrap_or_default();
    let mut positional: Vec<String> = Vec::new();
    let mut matc = PathBuf::from(home).join("Desktop/scenekit/tools/filament/bin/matc");
    let mut preset = None;
    let mut extra = Vec::new();
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--compile" => preset = Some(it.next().unwrap_or_else(|| usage())),
            "--matc" => matc = PathBuf::from(it.next().unwrap_or_else(|| usage())),
            "--matc-arg" => extra.push(it.next().unwrap_or_else(|| usage())),
            _ if a.starts_with("--") => usage(),
            _ => positional.push(a),
        }
    }
    if positional.len() != 2 {
        usage();
    }
    Args {
        manifest: PathBuf::from(&positional[0]),
        out_dir: PathBuf::from(&positional[1]),
        matc,
        preset,
        extra,
    }
}

fn preset_flags(name: &str) -> Vec<&'static str> {
    match name {
        "desktop" => vec!["-p", "all", "-a", "metal"],
        "desktop-mobile" => vec!["-p", "mobile", "-a", "metal", "-O", "-V", "motionVectors"],
        "ios" => vec!["-p", "mobile", "-a", "metal"],
        "android" => vec!["-p", "mobile", "-a", "opengl", "-a", "vulkan"],
        "validate" => vec!["-p", "mobile", "-a", "opengl", "-O", "--variant-filter", "stereo,motionVectors"],
        _ => usage(),
    }
}

fn compile(matc: &Path, flags: &[String], mat: &Path) -> Result<(), String> {
    let out = mat.with_extension("filamat");
    let res = Command::new(matc)
        .args(flags)
        .arg("-o")
        .arg(&out)
        .arg(mat)
        .output()
        .map_err(|e| format!("cannot run {}: {}", matc.display(), e))?;
    if res.status.success() {
        Ok(())
    } else {
        Err(format!(
            "{}{}",
            String::from_utf8_lossy(&res.stdout),
            String::from_utf8_lossy(&res.stderr)
        ))
    }
}

fn remove_stale_outputs(dir: &Path) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        let name = path.file_name().and_then(|name| name.to_str()).unwrap_or_default();
        let generated = name.ends_with(".params.json") || matches!(path.extension().and_then(|extension| extension.to_str()), Some("mat" | "filamat"));
        if generated {
            std::fs::remove_file(&path)?;
        }
    }
    Ok(())
}

fn main() {
    let args = parse();
    let text = std::fs::read_to_string(&args.manifest).unwrap_or_else(|e| {
        eprintln!("cannot read {}: {}", args.manifest.display(), e);
        std::process::exit(1);
    });
    let root = args.manifest.parent().map(Path::to_path_buf);
    let output = match generate_full(&text, &Options { asset_root: root }) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("error: {}", e);
            std::process::exit(1);
        }
    };
    std::fs::create_dir_all(&args.out_dir).unwrap_or_else(|e| {
        eprintln!("cannot create {}: {}", args.out_dir.display(), e);
        std::process::exit(1);
    });
    remove_stale_outputs(&args.out_dir).unwrap_or_else(|error| {
        eprintln!("cannot clean {}: {}", args.out_dir.display(), error);
        std::process::exit(1);
    });
    let mut flags: Vec<String> = args.preset.as_deref().map(preset_flags).unwrap_or_default().into_iter().map(String::from).collect();
    flags.extend(args.extra.iter().cloned());
    let mut failed = 0;
    for m in &output.materials {
        let params = serde_json::to_string_pretty(&m.params).unwrap_or_default();
        std::fs::write(args.out_dir.join(format!("{}.params.json", m.id)), params).unwrap_or_else(|e| {
            eprintln!("write failed: {}", e);
            std::process::exit(1);
        });
    }
    for shader in &output.shaders {
        let path = args.out_dir.join(format!("{}.mat", shader.file));
        std::fs::write(&path, &shader.source).unwrap_or_else(|e| {
            eprintln!("write failed: {}", e);
            std::process::exit(1);
        });
        if args.preset.is_some() {
            match compile(&args.matc, &flags, &path) {
                Ok(()) => println!("ok   {}", shader.file),
                Err(e) => {
                    failed += 1;
                    println!("FAIL {}\n{}", shader.file, e);
                }
            }
        } else {
            println!("wrote {}", shader.file);
        }
    }
    for w in &output.warnings {
        eprintln!("warning: {}", w);
    }
    if failed > 0 {
        std::process::exit(1);
    }
}
