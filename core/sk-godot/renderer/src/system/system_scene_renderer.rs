use crate::api::{LoadedScene, SceneRenderer};
use crate::model::RendererError;
use crate::system::{JavaHost, SystemLoadedScene};
use jni::objects::JValue;
use jni::strings::JNIStr;
use jni::{jni_sig, jni_str};
use std::path::Path;

#[derive(Debug)]
pub(crate) struct SystemSceneRenderer {
    host: JavaHost,
}

impl SystemSceneRenderer {
    pub(crate) fn new(host: JavaHost) -> Self {
        Self { host }
    }

    pub(crate) const CLASS: &JNIStr =
        jni_str!("ru/astrainteractive/scenekit/godot/jni/EmbeddedScene");
}

impl SceneRenderer for SystemSceneRenderer {
    fn open_scene(&self, folder: &Path) -> Result<Box<dyn LoadedScene>, RendererError> {
        let operation = "load the scene";
        let folder = folder.to_str().ok_or_else(|| RendererError::CallFailed {
            operation: operation.to_owned(),
            message: format!("the path {} is not Unicode", folder.display()),
        })?;
        let scene = self.host.call(operation, |env| {
            let folder = env.new_string(folder)?;
            let signature = jni_sig!(
                "(Ljava/lang/String;)Lru/astrainteractive/scenekit/godot/jni/EmbeddedScene;"
            );
            let arguments = [JValue::from(&folder)];
            let scene = env
                .call_static_method(Self::CLASS, jni_str!("open"), signature, &arguments)?
                .l()?;
            env.new_global_ref(scene)
        })?;
        Ok(Box::new(SystemLoadedScene::new(self.host.clone(), scene)))
    }
}
