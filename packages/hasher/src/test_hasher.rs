use super::*;

#[test]
fn sha1_and_sha256_match_known_vectors() {
    assert_eq!(
        sha1_bytes(b"abc"),
        "a9993e364706816aba3e25717850c26c9cd0d89d"
    );
    assert_eq!(
        sha256_bytes(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn streaming_hasher_matches_digest_helper() {
    let mut hasher = Hasher::sha1();
    hasher.update(b"a");
    hasher.update(b"bc");
    assert_eq!(hasher.algorithm(), HashAlgorithm::Sha1);
    assert_eq!(hasher.finish(), sha1_bytes(b"abc"));
    assert!(matches_hex("ABC", "abc"));
}
