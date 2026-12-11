use marline_palantir::sf_generator::{PalantirHasher, SuperFeatureGenerator};
use marline_palantir::types::Chunk;

fn sample_chunk(len: usize) -> Chunk {
    let mut v = Vec::with_capacity(len);
    let mut x: u64 = 0x9E37_79B9_7F4A_7C15;
    for _ in 0..len {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        v.push((x & 0xff) as u8);
    }
    Chunk::new(v)
}

#[test]
fn diag_matching_super_features() {
    for _ in 0..5 {
    let h1 = PalantirHasher::new(7, vec![4, 3, 2]);
    let h2 = PalantirHasher::new(7, vec![4, 3, 2]);
    let chunk = sample_chunk(8192);
    let s1 = h1.generate(&chunk);
    let s2 = h2.generate(&chunk);
    let matched = s1.iter().zip(s2.iter()).filter(|(a, b)| a == b).count();
    println!("DIAG: matching super-features = {matched}/{}", s1.len());
    }
}
