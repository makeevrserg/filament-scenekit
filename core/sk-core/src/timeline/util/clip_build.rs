use crate::manifest::model::Timeline;
use crate::timeline::model::{Channels, Clip, Track};
use crate::timeline::util::find_timeline_curve;
use std::time::Duration;

pub(crate) fn build_clip(timeline: &Timeline, channels: &mut Channels) -> Clip {
    let mut tracks = Vec::new();
    for object in &timeline.keyed_objects {
        for channel in &object.channels {
            let Some(curve) = find_timeline_curve(&channel.keyframes) else {
                continue;
            };
            let channel_index = channels.register(&object.target, &channel.property);
            tracks.push(Track {
                channel: channel_index,
                curve,
            });
        }
    }
    let secs = f64::from(timeline.duration);
    let duration = Duration::try_from_secs_f64(secs).unwrap_or(Duration::ZERO);
    Clip { duration, tracks }
}
