use crate::curl::model::{CurlCache, CurlPaths};
use crate::manifest::model::BakedCurlPaths;
use crate::math::model::Vec3;
use crate::scene::model::Instance;

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
const PAD: u8 = b'=';

fn encode_base64(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let triple = chunk.iter().enumerate().fold(0u32, |acc, (index, &byte)| {
            acc | u32::from(byte) << (16 - 8 * index)
        });
        for index in 0..4 {
            let symbol = if index <= chunk.len() {
                ALPHABET[(triple >> (18 - 6 * index) & 63) as usize]
            } else {
                PAD
            };
            out.push(char::from(symbol));
        }
    }
    out
}

const INVALID: u8 = 0xFF;
const DECODE: [u8; 256] = {
    let mut table = [INVALID; 256];
    let mut index = 0;
    while index < ALPHABET.len() {
        table[ALPHABET[index] as usize] = index as u8;
        index += 1;
    }
    table
};

fn decode_symbol(symbol: u8) -> Option<u32> {
    let value = DECODE[symbol as usize];
    (value != INVALID).then_some(u32::from(value))
}

fn decode_base64(text: &str) -> Option<Vec<u8>> {
    let bytes = text.as_bytes();
    if !bytes.len().is_multiple_of(4) {
        return None;
    }
    let mut out = Vec::with_capacity(bytes.len() / 4 * 3);
    for chunk in bytes.chunks(4) {
        let padding = chunk.iter().rev().take_while(|&&byte| byte == PAD).count();
        if padding > 2 {
            return None;
        }
        let mut triple = 0u32;
        for &symbol in &chunk[..4 - padding] {
            triple = triple << 6 | decode_symbol(symbol)?;
        }
        triple <<= 6 * padding as u32;
        out.extend_from_slice(&triple.to_be_bytes()[1..4 - padding]);
    }
    Some(out)
}

fn is_same_point(left: Vec3, right: Vec3) -> bool {
    left.iter()
        .zip(right)
        .all(|(&a, b)| a.to_bits() == b.to_bits())
}

pub(crate) fn encode_baked_curl_paths(
    node: &str,
    slot: Option<usize>,
    built: &CurlPaths,
) -> Option<BakedCurlPaths> {
    let scale = *built.scales.first()?;
    let is_uniform = built
        .scales
        .iter()
        .all(|value| value.to_bits() == scale.to_bits());
    let is_traced = built.paths.iter().any(|path| path.len() > 1);
    if !is_uniform || !is_traced {
        return None;
    }
    let bytes: Vec<u8> = built
        .paths
        .iter()
        .flatten()
        .flatten()
        .flat_map(|value| value.to_le_bytes())
        .collect();
    Some(BakedCurlPaths {
        node: node.to_string(),
        slot,
        key: built.key,
        scale_bits: scale.to_bits(),
        lengths: built.paths.iter().map(|path| path.len() as u32).collect(),
        ended: built
            .ended
            .iter()
            .enumerate()
            .filter(|(_, ended)| **ended)
            .map(|(index, _)| index as u32)
            .collect(),
        points: encode_base64(&bytes),
    })
}

pub(crate) fn decode_baked_curl_paths(baked: &BakedCurlPaths) -> Option<CurlPaths> {
    let bytes = decode_base64(&baked.points)?;
    let (words, rest) = bytes.as_chunks::<4>();
    let floats: Vec<f32> = words.iter().map(|&word| f32::from_le_bytes(word)).collect();
    let total: usize = baked.lengths.iter().map(|&length| length as usize).sum();
    let count = baked.lengths.len();
    let is_valid = rest.is_empty()
        && total * 3 == floats.len()
        && baked.lengths.iter().all(|&length| length > 0)
        && baked.ended.iter().all(|&index| (index as usize) < count);
    if !is_valid {
        return None;
    }
    let mut points = floats.as_chunks::<3>().0.iter().copied();
    let paths = baked
        .lengths
        .iter()
        .map(|&length| points.by_ref().take(length as usize).collect())
        .collect();
    let mut ended = vec![false; count];
    for &index in &baked.ended {
        ended[index as usize] = true;
    }
    Some(CurlPaths {
        key: baked.key,
        scales: vec![f32::from_bits(baked.scale_bits); count],
        paths,
        ended,
        motions: Vec::new(),
        cursor: 0,
    })
}

pub(crate) fn build_seeded_curl_cache(
    baked: Option<&CurlPaths>,
    instances: &[Instance],
) -> CurlCache {
    let paths = baked
        .filter(|built| {
            built.paths.len() == instances.len()
                && built
                    .paths
                    .iter()
                    .zip(instances)
                    .all(|(path, instance)| is_same_point(path[0], instance.rest))
        })
        .cloned();
    CurlCache {
        paths,
        wobble: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_round_trips_every_tail_length() {
        for length in 0..10 {
            let bytes: Vec<u8> = (0..length).map(|index| (index * 37 + 250) as u8).collect();
            assert_eq!(decode_base64(&encode_base64(&bytes)), Some(bytes));
        }
        assert_eq!(encode_base64(b"Man"), "TWFu");
        assert_eq!(encode_base64(b"Ma"), "TWE=");
    }

    #[test]
    fn baked_paths_round_trip() {
        let built = CurlPaths {
            key: [7, 2, 0.4f32.to_bits(), 2],
            scales: vec![1.3; 2],
            paths: vec![
                vec![[0.0, -0.0, 1.5], [0.1, f32::MIN_POSITIVE, 2.0]],
                vec![[3.0, 4.0, 5.0]],
            ],
            ended: vec![false, true],
            motions: Vec::new(),
            cursor: 0,
        };
        let baked = encode_baked_curl_paths("n", Some(1), &built);
        let decoded = baked.as_ref().and_then(decode_baked_curl_paths);
        assert_eq!(decoded, Some(built));
    }
}
