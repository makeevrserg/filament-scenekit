use crate::curl::model::{CurlBinaryError, CurlPaths, DecodedCurlPaths};
use crate::curl::util::{decode_curl_binary, encode_curl_binary};

fn build_sample_paths() -> CurlPaths {
    CurlPaths {
        key: [7, 2, 0.4f32.to_bits(), 2],
        scales: vec![1.3; 2],
        paths: vec![
            vec![[0.0, -0.0, 1.5], [0.1, f32::MIN_POSITIVE, 2.0]],
            vec![[3.0, 4.0, 5.0]],
        ],
        ended: vec![false, true],
        motions: Vec::new(),
        cursor: 0,
    }
}

#[test]
fn given_valid_curl_paths_when_encoded_and_decoded_then_round_trips_exact_bits() {
    let built = build_sample_paths();

    let encoded_some = encode_curl_binary("node_a", Some(3), &built).expect("encode with slot");
    let decoded_some = decode_curl_binary(&encoded_some).expect("decode with slot");
    assert_eq!(
        decoded_some,
        DecodedCurlPaths {
            node: "node_a".to_string(),
            slot: Some(3),
            paths: built.clone(),
        }
    );

    let encoded_none = encode_curl_binary("node_b", None, &built).expect("encode without slot");
    let decoded_none = decode_curl_binary(&encoded_none).expect("decode without slot");
    assert_eq!(
        decoded_none,
        DecodedCurlPaths {
            node: "node_b".to_string(),
            slot: None,
            paths: built,
        }
    );
}

#[test]
fn given_corrupt_curl_binary_when_decoded_then_returns_expected_error() {
    let built = build_sample_paths();
    let valid = encode_curl_binary("node_a", Some(0), &built).expect("encode");

    let mut bad_magic = valid.clone();
    bad_magic[0] = b'X';
    assert_eq!(
        decode_curl_binary(&bad_magic),
        Err(CurlBinaryError::InvalidMagic)
    );

    let mut bad_version = valid.clone();
    bad_version[4..8].copy_from_slice(&2u32.to_le_bytes());
    assert_eq!(
        decode_curl_binary(&bad_version),
        Err(CurlBinaryError::UnsupportedVersion { version: 2 })
    );

    let mut trailing = valid.clone();
    trailing.push(0);
    assert_eq!(
        decode_curl_binary(&trailing),
        Err(CurlBinaryError::TrailingBytes { remaining: 1 })
    );

    let truncated = &valid[..valid.len() - 4];
    assert!(matches!(
        decode_curl_binary(truncated),
        Err(CurlBinaryError::Truncated { .. })
    ));

    let mut bad_slot = valid.clone();
    let slot_offset = 12 + "node_a".len();
    bad_slot[slot_offset..slot_offset + 4].copy_from_slice(&(-2i32).to_le_bytes());
    assert_eq!(
        decode_curl_binary(&bad_slot),
        Err(CurlBinaryError::InvalidSlot { slot: -2 })
    );
}

#[test]
fn given_invalid_path_metadata_when_decoded_then_rejects_zero_length_and_out_of_bounds_ended() {
    let built = build_sample_paths();
    let valid = encode_curl_binary("n", Some(0), &built).expect("encode");
    let lengths_offset = 12 + 1 + 4 + 16 + 4 + 4;

    let mut zero_len = valid.clone();
    zero_len[lengths_offset..lengths_offset + 4].copy_from_slice(&0u32.to_le_bytes());
    assert_eq!(
        decode_curl_binary(&zero_len),
        Err(CurlBinaryError::ZeroLengthPath { index: 0 })
    );

    let ended_offset = lengths_offset + 2 * 4 + 4;
    let mut bad_ended = valid;
    bad_ended[ended_offset..ended_offset + 4].copy_from_slice(&99u32.to_le_bytes());
    assert_eq!(
        decode_curl_binary(&bad_ended),
        Err(CurlBinaryError::EndedOutOfBounds {
            index: 99,
            path_count: 2,
        })
    );
}
