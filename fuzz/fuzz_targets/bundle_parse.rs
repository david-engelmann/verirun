#![no_main]
#![forbid(unsafe_code)]

use libfuzzer_sys::fuzz_target;
use verirun_core::bundle::{decode_bundle, encode_bundle, verify_bundle_bytes};
use verirun_core::digest::{Digest, DomainTag, HasherFactory, StreamingHasher};

struct FuzzHasher(Vec<u8>);

impl StreamingHasher for FuzzHasher {
    fn update(&mut self, bytes: &[u8]) {
        self.0.extend_from_slice(bytes);
    }

    fn finalize(self: Box<Self>) -> Digest {
        let mut out = [0x3C_u8; 32];
        for (i, b) in self.0.iter().enumerate() {
            out[i % 32] = out[i % 32].wrapping_add(*b).rotate_left(3);
        }
        Digest::from_bytes(out)
    }
}

struct FuzzFactory;

impl HasherFactory for FuzzFactory {
    fn new_hasher(&self, _tag: DomainTag) -> Box<dyn StreamingHasher> {
        Box::new(FuzzHasher(Vec::new()))
    }
}

fuzz_target!(|data: &[u8]| {
    if let Ok(decoded) = decode_bundle(data) {
        let reencoded = encode_bundle(
            &decoded.manifest_digest,
            &decoded.manifest_bytes,
            &decoded.blobs,
        );
        assert_eq!(reencoded, data);
    }
    let _ = verify_bundle_bytes(data, &FuzzFactory);
});
