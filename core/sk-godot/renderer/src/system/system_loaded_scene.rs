use crate::api::LoadedScene;
use crate::model::{BindingValue, Frame, FrameSize, RendererError, ViewCamera};
use crate::system::JavaHost;
use jni::errors::{Error, JniError};
use jni::objects::{JObject, JValue};
use jni::refs::Global;
use jni::{jni_sig, jni_str};
use std::mem;
use std::time::Duration;

#[derive(Debug)]
pub(crate) struct SystemLoadedScene {
    host: JavaHost,
    scene: Global<JObject<'static>>,
}

impl SystemLoadedScene {
    pub(crate) fn new(host: JavaHost, scene: Global<JObject<'static>>) -> Self {
        Self { host, scene }
    }

    fn parse_side(side: u32) -> jni::errors::Result<i32> {
        i32::try_from(side).map_err(|_| Error::JniCall(JniError::InvalidArguments))
    }

    const BYTES_PER_PIXEL: usize = 4;
}

impl LoadedScene for SystemLoadedScene {
    fn set_binding(&self, id: &str, value: &BindingValue) -> Result<(), RendererError> {
        self.host.call(&format!("set the binding {id}"), |env| {
            let name = env.new_string(id)?;
            let name = JValue::from(&name);
            match value {
                BindingValue::Bool(flag) => env.call_method(
                    &self.scene,
                    jni_str!("setBoolean"),
                    jni_sig!("(Ljava/lang/String;Z)V"),
                    &[name, JValue::from(*flag)],
                )?,
                BindingValue::Number(number) => env.call_method(
                    &self.scene,
                    jni_str!("setNumber"),
                    jni_sig!("(Ljava/lang/String;D)V"),
                    &[name, JValue::from(*number)],
                )?,
                BindingValue::Text(text) => {
                    let text = env.new_string(text)?;
                    env.call_method(
                        &self.scene,
                        jni_str!("setText"),
                        jni_sig!("(Ljava/lang/String;Ljava/lang/String;)V"),
                        &[name, JValue::from(&text)],
                    )?
                }
            }
            .v()
        })
    }

    fn fire_trigger(&self, id: &str) -> Result<(), RendererError> {
        self.host.call(&format!("fire the trigger {id}"), |env| {
            let name = env.new_string(id)?;
            env.call_method(
                &self.scene,
                jni_str!("fireTrigger"),
                jni_sig!("(Ljava/lang/String;)V"),
                &[JValue::from(&name)],
            )?
            .v()
        })
    }

    fn set_camera(&self, camera: &ViewCamera) -> Result<(), RendererError> {
        self.host.call("set the camera", |env| {
            let model = env.new_float_array(camera.model.len())?;
            model.set_region(env, 0, &camera.model)?;
            let projection = env.new_double_array(camera.projection.len())?;
            projection.set_region(env, 0, &camera.projection)?;
            env.call_method(
                &self.scene,
                jni_str!("setCamera"),
                jni_sig!("([F[DDD)V"),
                &[
                    JValue::from(&model),
                    JValue::from(&projection),
                    JValue::from(camera.near),
                    JValue::from(camera.far),
                ],
            )?
            .v()
        })
    }

    fn advance(&self, elapsed: Duration) -> Result<(), RendererError> {
        self.host.call("advance the scene", |env| {
            let seconds = JValue::from(elapsed.as_secs_f32());
            env.call_method(&self.scene, jni_str!("step"), jni_sig!("(F)V"), &[seconds])?
                .v()
        })
    }

    #[expect(
        unsafe_code,
        reason = "the renderer writes into memory of this process"
    )]
    fn render_frame(&self, size: FrameSize) -> Result<Frame, RendererError> {
        let FrameSize { width, height } = size;
        let length = width as usize * height as usize * Self::BYTES_PER_PIXEL;
        let mut rgba = vec![0_u8; length];
        let target = rgba.as_mut_ptr();
        self.host
            .call(&format!("draw a {width}x{height} frame"), |env| {
                // SAFETY: the target has the length passed with it and outlives the call, and the
                // renderer keeps no reference to the buffer after the frame is read.
                let pixels = unsafe { env.new_direct_byte_buffer(target, length) }?;
                env.call_method(
                    &self.scene,
                    jni_str!("render"),
                    jni_sig!("(IILjava/nio/ByteBuffer;)V"),
                    &[
                        JValue::from(Self::parse_side(width)?),
                        JValue::from(Self::parse_side(height)?),
                        JValue::from(&pixels),
                    ],
                )?
                .v()
            })?;
        Ok(Frame { size, rgba })
    }
}

impl Drop for SystemLoadedScene {
    fn drop(&mut self) {
        let scene = mem::take(&mut self.scene);
        let closed = self.host.call("close the scene", move |env| {
            env.call_method(&scene, jni_str!("close"), jni_sig!("()V"), &[])?
                .v()
        });
        debug_assert!(closed.is_ok(), "{closed:?}");
    }
}
