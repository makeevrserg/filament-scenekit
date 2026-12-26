use crate::manifest::model::{Channel, KeyedObject, Keyframe, Tangent, Timeline};
use crate::timeline::model::TimelineBinaryError;
use serde_json::{Map, Number, Value as Json};

const TIMELINE_BINARY_MAGIC: [u8; 4] = *b"SKA1";
const TIMELINE_BINARY_VERSION: u32 = 1;

const INTERP_MASK: u8 = 0b0000_0011;
const INTERP_NONE: u8 = 0;
const INTERP_LINEAR: u8 = 1;
const INTERP_STEP: u8 = 2;
const INTERP_SPLINE: u8 = 3;
const FLAG_TANGENT_MODE: u8 = 1 << 2;
const FLAG_TANGENT_IN: u8 = 1 << 3;
const FLAG_TANGENT_OUT: u8 = 1 << 4;
const FLAG_BROKEN: u8 = 1 << 5;
const FLAG_CUSTOM_INTERP: u8 = 1 << 6;
const FLAG_RESERVED: u8 = 1 << 7;

const TAG_JSON: u8 = 0;
const TAG_WRAPPED_NUMBER: u8 = 1;
const TAG_WRAPPED_F64_ARRAY: u8 = 2;
const TAG_WRAPPED_BOOL: u8 = 3;
const TAG_WRAPPED_STRING: u8 = 4;
const TAG_BARE_NUMBER: u8 = 5;
const TAG_BARE_F64_ARRAY: u8 = 6;
const TAG_KIND_NUMBER: u8 = 7;
const TAG_KIND_VEC3: u8 = 8;
const TAG_KIND_COLOR: u8 = 9;
const TAG_KIND_BOOL: u8 = 10;
const TAG_KIND_TEXT: u8 = 11;

fn write_u32_len(out: &mut Vec<u8>, len: usize) -> Result<(), TimelineBinaryError> {
    let value = u32::try_from(len).map_err(|_| TimelineBinaryError::LengthOverflow)?;
    out.extend_from_slice(&value.to_le_bytes());
    Ok(())
}

fn write_str(out: &mut Vec<u8>, text: &str) -> Result<(), TimelineBinaryError> {
    write_u32_len(out, text.len())?;
    out.extend_from_slice(text.as_bytes());
    Ok(())
}

fn write_f64_slice(out: &mut Vec<u8>, values: &[f64]) -> Result<(), TimelineBinaryError> {
    write_u32_len(out, values.len())?;
    for &value in values {
        out.extend_from_slice(&value.to_le_bytes());
    }
    Ok(())
}

fn collect_f64_array(items: &[Json]) -> Option<Vec<f64>> {
    items
        .iter()
        .map(|item| match item {
            Json::Number(number) if number.is_f64() => number.as_f64(),
            _ => None,
        })
        .collect()
}

fn extract_color_rgb(map: &Map<String, Json>) -> Option<[f64; 3]> {
    if map.len() != 3 {
        return None;
    }
    let read = |key: &str| match map.get(key)? {
        Json::Number(number) if number.is_f64() => number.as_f64(),
        _ => None,
    };
    Some([read("r")?, read("g")?, read("b")?])
}

fn try_encode_wrapped_value(out: &mut Vec<u8>, inner: &Json) -> Result<bool, TimelineBinaryError> {
    match inner {
        Json::Number(number) if number.is_f64() => {
            let Some(value) = number.as_f64() else {
                return Ok(false);
            };
            out.push(TAG_WRAPPED_NUMBER);
            out.extend_from_slice(&value.to_le_bytes());
            Ok(true)
        }
        Json::Array(items) => {
            let Some(values) = collect_f64_array(items) else {
                return Ok(false);
            };
            out.push(TAG_WRAPPED_F64_ARRAY);
            write_f64_slice(out, &values)?;
            Ok(true)
        }
        Json::Bool(flag) => {
            out.push(TAG_WRAPPED_BOOL);
            out.push(u8::from(*flag));
            Ok(true)
        }
        Json::String(text) => {
            out.push(TAG_WRAPPED_STRING);
            write_str(out, text)?;
            Ok(true)
        }
        _ => Ok(false),
    }
}

fn try_encode_kinded_value(
    out: &mut Vec<u8>,
    kind: &str,
    inner: &Json,
) -> Result<bool, TimelineBinaryError> {
    match (kind, inner) {
        ("number", Json::Number(number)) if number.is_f64() => {
            let Some(value) = number.as_f64() else {
                return Ok(false);
            };
            out.push(TAG_KIND_NUMBER);
            out.extend_from_slice(&value.to_le_bytes());
            Ok(true)
        }
        ("vec3", Json::Array(items)) if items.len() == 3 => {
            let Some(values) = collect_f64_array(items) else {
                return Ok(false);
            };
            out.push(TAG_KIND_VEC3);
            for value in values {
                out.extend_from_slice(&value.to_le_bytes());
            }
            Ok(true)
        }
        ("color", Json::Object(rgb)) => {
            let Some(channels) = extract_color_rgb(rgb) else {
                return Ok(false);
            };
            out.push(TAG_KIND_COLOR);
            for channel in channels {
                out.extend_from_slice(&channel.to_le_bytes());
            }
            Ok(true)
        }
        ("bool", Json::Bool(flag)) => {
            out.push(TAG_KIND_BOOL);
            out.push(u8::from(*flag));
            Ok(true)
        }
        ("text", Json::String(text)) => {
            out.push(TAG_KIND_TEXT);
            write_str(out, text)?;
            Ok(true)
        }
        _ => Ok(false),
    }
}

fn try_encode_object_value(
    out: &mut Vec<u8>,
    map: &Map<String, Json>,
) -> Result<bool, TimelineBinaryError> {
    if map.len() == 1
        && let Some(inner) = map.get("value")
    {
        return try_encode_wrapped_value(out, inner);
    }
    if map.len() == 2
        && let (Some(kind), Some(inner)) =
            (map.get("kind").and_then(Json::as_str), map.get("value"))
    {
        return try_encode_kinded_value(out, kind, inner);
    }
    Ok(false)
}

fn encode_json_value(out: &mut Vec<u8>, value: &Json) -> Result<(), TimelineBinaryError> {
    match value {
        Json::Number(number) if number.is_f64() => {
            if let Some(scalar) = number.as_f64() {
                out.push(TAG_BARE_NUMBER);
                out.extend_from_slice(&scalar.to_le_bytes());
                return Ok(());
            }
        }
        Json::Array(items) => {
            if let Some(values) = collect_f64_array(items) {
                out.push(TAG_BARE_F64_ARRAY);
                write_f64_slice(out, &values)?;
                return Ok(());
            }
        }
        Json::Object(map) if try_encode_object_value(out, map)? => {
            return Ok(());
        }
        _ => {}
    }
    let encoded = serde_json::to_vec(value).map_err(|error| TimelineBinaryError::InvalidJson {
        reason: error.to_string(),
    })?;
    out.push(TAG_JSON);
    write_u32_len(out, encoded.len())?;
    out.extend_from_slice(&encoded);
    Ok(())
}

fn encode_tangent(out: &mut Vec<u8>, tangent: &Tangent) -> Result<(), TimelineBinaryError> {
    out.extend_from_slice(&tangent.dt.to_le_bytes());
    encode_json_value(out, &tangent.dv)
}

fn encode_keyframe(out: &mut Vec<u8>, frame: &Keyframe) -> Result<(), TimelineBinaryError> {
    out.extend_from_slice(&frame.time.to_le_bytes());
    let (interp_bits, custom_interp) = match frame.interpolation.as_deref() {
        None => (INTERP_NONE, None),
        Some("linear") => (INTERP_LINEAR, None),
        Some("step") => (INTERP_STEP, None),
        Some("spline") => (INTERP_SPLINE, None),
        Some(other) => (FLAG_CUSTOM_INTERP, Some(other)),
    };
    let mut flags = interp_bits;
    if frame.tangent_mode.is_some() {
        flags |= FLAG_TANGENT_MODE;
    }
    if frame.tangent_in.is_some() {
        flags |= FLAG_TANGENT_IN;
    }
    if frame.tangent_out.is_some() {
        flags |= FLAG_TANGENT_OUT;
    }
    if frame.broken {
        flags |= FLAG_BROKEN;
    }
    out.push(flags);
    if let Some(interp) = custom_interp {
        write_str(out, interp)?;
    }
    if let Some(mode) = frame.tangent_mode.as_deref() {
        write_str(out, mode)?;
    }
    if let Some(tangent) = &frame.tangent_in {
        encode_tangent(out, tangent)?;
    }
    if let Some(tangent) = &frame.tangent_out {
        encode_tangent(out, tangent)?;
    }
    encode_json_value(out, &frame.value)
}

fn encode_channel(out: &mut Vec<u8>, channel: &Channel) -> Result<(), TimelineBinaryError> {
    write_str(out, &channel.property)?;
    write_str(out, &channel.value_kind)?;
    write_u32_len(out, channel.keyframes.len())?;
    for frame in &channel.keyframes {
        encode_keyframe(out, frame)?;
    }
    Ok(())
}

fn encode_object(out: &mut Vec<u8>, object: &KeyedObject) -> Result<(), TimelineBinaryError> {
    write_str(out, &object.target)?;
    write_u32_len(out, object.channels.len())?;
    for channel in &object.channels {
        encode_channel(out, channel)?;
    }
    Ok(())
}

fn encode_timeline(out: &mut Vec<u8>, timeline: &Timeline) -> Result<(), TimelineBinaryError> {
    write_str(out, &timeline.id)?;
    out.extend_from_slice(&timeline.duration.to_le_bytes());
    write_str(out, &timeline.loop_mode)?;
    write_u32_len(out, timeline.keyed_objects.len())?;
    for object in &timeline.keyed_objects {
        encode_object(out, object)?;
    }
    Ok(())
}

pub fn encode_timelines(timelines: &[Timeline]) -> Result<Vec<u8>, TimelineBinaryError> {
    let mut out = Vec::new();
    out.extend_from_slice(&TIMELINE_BINARY_MAGIC);
    out.extend_from_slice(&TIMELINE_BINARY_VERSION.to_le_bytes());
    write_u32_len(&mut out, timelines.len())?;
    for timeline in timelines {
        encode_timeline(&mut out, timeline)?;
    }
    Ok(out)
}

fn take_slice<'a>(
    bytes: &'a [u8],
    cursor: &mut usize,
    len: usize,
) -> Result<&'a [u8], TimelineBinaryError> {
    let start = *cursor;
    let end = start
        .checked_add(len)
        .ok_or(TimelineBinaryError::Truncated { offset: start })?;
    let slice = bytes
        .get(start..end)
        .ok_or(TimelineBinaryError::Truncated { offset: start })?;
    *cursor = end;
    Ok(slice)
}

fn read_u8(bytes: &[u8], cursor: &mut usize) -> Result<u8, TimelineBinaryError> {
    Ok(take_slice(bytes, cursor, 1)?[0])
}

fn read_u32_le(bytes: &[u8], cursor: &mut usize) -> Result<u32, TimelineBinaryError> {
    let slice = take_slice(bytes, cursor, size_of::<u32>())?;
    let array: [u8; 4] = slice
        .try_into()
        .map_err(|_| TimelineBinaryError::Truncated { offset: *cursor })?;
    Ok(u32::from_le_bytes(array))
}

fn read_f32_le(bytes: &[u8], cursor: &mut usize) -> Result<f32, TimelineBinaryError> {
    Ok(f32::from_bits(read_u32_le(bytes, cursor)?))
}

fn read_f64_le(bytes: &[u8], cursor: &mut usize) -> Result<f64, TimelineBinaryError> {
    let slice = take_slice(bytes, cursor, size_of::<f64>())?;
    let array: [u8; 8] = slice
        .try_into()
        .map_err(|_| TimelineBinaryError::Truncated { offset: *cursor })?;
    Ok(f64::from_le_bytes(array))
}

fn read_bool(bytes: &[u8], cursor: &mut usize) -> Result<bool, TimelineBinaryError> {
    match read_u8(bytes, cursor)? {
        0 => Ok(false),
        1 => Ok(true),
        value => Err(TimelineBinaryError::InvalidBool { value }),
    }
}

fn read_str(bytes: &[u8], cursor: &mut usize) -> Result<String, TimelineBinaryError> {
    let len = read_u32_le(bytes, cursor)? as usize;
    let slice = take_slice(bytes, cursor, len)?;
    std::str::from_utf8(slice)
        .map(str::to_owned)
        .map_err(|_| TimelineBinaryError::InvalidUtf8)
}

fn build_json_f64(value: f64) -> Result<Json, TimelineBinaryError> {
    Number::from_f64(value)
        .map(Json::Number)
        .ok_or(TimelineBinaryError::InvalidFloat)
}

fn read_json_f64_vec(bytes: &[u8], cursor: &mut usize) -> Result<Vec<Json>, TimelineBinaryError> {
    let count = read_u32_le(bytes, cursor)? as usize;
    let byte_len = count
        .checked_mul(size_of::<f64>())
        .ok_or(TimelineBinaryError::Truncated { offset: *cursor })?;
    let slice = take_slice(bytes, cursor, byte_len)?;
    let (chunks, _) = slice.as_chunks::<8>();
    chunks
        .iter()
        .copied()
        .map(|chunk| build_json_f64(f64::from_le_bytes(chunk)))
        .collect()
}

fn build_wrapped_json(kind: Option<&str>, inner: Json) -> Json {
    let mut map = Map::with_capacity(if kind.is_some() { 2 } else { 1 });
    if let Some(kind_name) = kind {
        map.insert("kind".to_string(), Json::String(kind_name.to_string()));
    }
    map.insert("value".to_string(), inner);
    Json::Object(map)
}

fn decode_color_json(bytes: &[u8], cursor: &mut usize) -> Result<Json, TimelineBinaryError> {
    let red = build_json_f64(read_f64_le(bytes, cursor)?)?;
    let green = build_json_f64(read_f64_le(bytes, cursor)?)?;
    let blue = build_json_f64(read_f64_le(bytes, cursor)?)?;
    let mut rgb = Map::with_capacity(3);
    rgb.insert("r".to_string(), red);
    rgb.insert("g".to_string(), green);
    rgb.insert("b".to_string(), blue);
    Ok(build_wrapped_json(Some("color"), Json::Object(rgb)))
}

fn decode_vec3_json(bytes: &[u8], cursor: &mut usize) -> Result<Json, TimelineBinaryError> {
    let x = build_json_f64(read_f64_le(bytes, cursor)?)?;
    let y = build_json_f64(read_f64_le(bytes, cursor)?)?;
    let z = build_json_f64(read_f64_le(bytes, cursor)?)?;
    Ok(build_wrapped_json(Some("vec3"), Json::Array(vec![x, y, z])))
}

fn decode_json_value(bytes: &[u8], cursor: &mut usize) -> Result<Json, TimelineBinaryError> {
    let tag = read_u8(bytes, cursor)?;
    match tag {
        TAG_JSON => {
            let len = read_u32_le(bytes, cursor)? as usize;
            let raw = take_slice(bytes, cursor, len)?;
            serde_json::from_slice(raw).map_err(|error| TimelineBinaryError::InvalidJson {
                reason: error.to_string(),
            })
        }
        TAG_WRAPPED_NUMBER => Ok(build_wrapped_json(
            None,
            build_json_f64(read_f64_le(bytes, cursor)?)?,
        )),
        TAG_WRAPPED_F64_ARRAY => Ok(build_wrapped_json(
            None,
            Json::Array(read_json_f64_vec(bytes, cursor)?),
        )),
        TAG_WRAPPED_BOOL => Ok(build_wrapped_json(
            None,
            Json::Bool(read_bool(bytes, cursor)?),
        )),
        TAG_WRAPPED_STRING => Ok(build_wrapped_json(
            None,
            Json::String(read_str(bytes, cursor)?),
        )),
        TAG_BARE_NUMBER => build_json_f64(read_f64_le(bytes, cursor)?),
        TAG_BARE_F64_ARRAY => Ok(Json::Array(read_json_f64_vec(bytes, cursor)?)),
        TAG_KIND_NUMBER => Ok(build_wrapped_json(
            Some("number"),
            build_json_f64(read_f64_le(bytes, cursor)?)?,
        )),
        TAG_KIND_VEC3 => decode_vec3_json(bytes, cursor),
        TAG_KIND_COLOR => decode_color_json(bytes, cursor),
        TAG_KIND_BOOL => Ok(build_wrapped_json(
            Some("bool"),
            Json::Bool(read_bool(bytes, cursor)?),
        )),
        TAG_KIND_TEXT => Ok(build_wrapped_json(
            Some("text"),
            Json::String(read_str(bytes, cursor)?),
        )),
        _ => Err(TimelineBinaryError::InvalidValueTag { tag }),
    }
}

fn decode_tangent(bytes: &[u8], cursor: &mut usize) -> Result<Tangent, TimelineBinaryError> {
    let dt = read_f32_le(bytes, cursor)?;
    let dv = decode_json_value(bytes, cursor)?;
    Ok(Tangent { dt, dv })
}

fn decode_interpolation(
    flags: u8,
    bytes: &[u8],
    cursor: &mut usize,
) -> Result<Option<String>, TimelineBinaryError> {
    let is_custom = flags & FLAG_CUSTOM_INTERP != 0;
    let code = flags & INTERP_MASK;
    if is_custom {
        if code != 0 {
            return Err(TimelineBinaryError::InvalidFlags { flags });
        }
        return Ok(Some(read_str(bytes, cursor)?));
    }
    let name = match code {
        INTERP_NONE => None,
        INTERP_LINEAR => Some("linear"),
        INTERP_STEP => Some("step"),
        INTERP_SPLINE => Some("spline"),
        _ => return Err(TimelineBinaryError::InvalidFlags { flags }),
    };
    Ok(name.map(str::to_owned))
}

fn decode_keyframe(bytes: &[u8], cursor: &mut usize) -> Result<Keyframe, TimelineBinaryError> {
    let time = read_f32_le(bytes, cursor)?;
    let flags = read_u8(bytes, cursor)?;
    if flags & FLAG_RESERVED != 0 {
        return Err(TimelineBinaryError::InvalidFlags { flags });
    }
    let interpolation = decode_interpolation(flags, bytes, cursor)?;
    let tangent_mode = if flags & FLAG_TANGENT_MODE != 0 {
        Some(read_str(bytes, cursor)?)
    } else {
        None
    };
    let tangent_in = if flags & FLAG_TANGENT_IN != 0 {
        Some(decode_tangent(bytes, cursor)?)
    } else {
        None
    };
    let tangent_out = if flags & FLAG_TANGENT_OUT != 0 {
        Some(decode_tangent(bytes, cursor)?)
    } else {
        None
    };
    let broken = flags & FLAG_BROKEN != 0;
    let value = decode_json_value(bytes, cursor)?;
    Ok(Keyframe {
        time,
        value,
        interpolation,
        tangent_mode,
        tangent_in,
        tangent_out,
        broken,
    })
}

fn decode_channel(bytes: &[u8], cursor: &mut usize) -> Result<Channel, TimelineBinaryError> {
    let property = read_str(bytes, cursor)?;
    let value_kind = read_str(bytes, cursor)?;
    let count = read_u32_le(bytes, cursor)? as usize;
    let remaining = bytes.len().saturating_sub(*cursor);
    let mut keyframes = Vec::with_capacity(count.min(remaining));
    for _ in 0..count {
        keyframes.push(decode_keyframe(bytes, cursor)?);
    }
    Ok(Channel {
        property,
        value_kind,
        keyframes,
    })
}

fn decode_object(bytes: &[u8], cursor: &mut usize) -> Result<KeyedObject, TimelineBinaryError> {
    let target = read_str(bytes, cursor)?;
    let count = read_u32_le(bytes, cursor)? as usize;
    let remaining = bytes.len().saturating_sub(*cursor);
    let mut channels = Vec::with_capacity(count.min(remaining));
    for _ in 0..count {
        channels.push(decode_channel(bytes, cursor)?);
    }
    Ok(KeyedObject { target, channels })
}

fn decode_timeline(bytes: &[u8], cursor: &mut usize) -> Result<Timeline, TimelineBinaryError> {
    let id = read_str(bytes, cursor)?;
    let duration = read_f32_le(bytes, cursor)?;
    let loop_mode = read_str(bytes, cursor)?;
    let count = read_u32_le(bytes, cursor)? as usize;
    let remaining = bytes.len().saturating_sub(*cursor);
    let mut keyed_objects = Vec::with_capacity(count.min(remaining));
    for _ in 0..count {
        keyed_objects.push(decode_object(bytes, cursor)?);
    }
    Ok(Timeline {
        id,
        duration,
        loop_mode,
        keyed_objects,
    })
}

pub fn decode_timelines(bytes: &[u8]) -> Result<Vec<Timeline>, TimelineBinaryError> {
    let mut cursor = 0usize;
    let magic = take_slice(bytes, &mut cursor, 4)?;
    if magic != TIMELINE_BINARY_MAGIC {
        return Err(TimelineBinaryError::InvalidMagic);
    }
    let version = read_u32_le(bytes, &mut cursor)?;
    if version != TIMELINE_BINARY_VERSION {
        return Err(TimelineBinaryError::UnsupportedVersion { version });
    }
    let count = read_u32_le(bytes, &mut cursor)? as usize;
    let remaining = bytes.len().saturating_sub(cursor);
    let mut timelines = Vec::with_capacity(count.min(remaining));
    for _ in 0..count {
        timelines.push(decode_timeline(bytes, &mut cursor)?);
    }
    let trailing = bytes.len().saturating_sub(cursor);
    if trailing != 0 {
        return Err(TimelineBinaryError::TrailingBytes {
            remaining: trailing,
        });
    }
    Ok(timelines)
}
