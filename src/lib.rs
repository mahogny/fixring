pub fn ring_version_probe() -> bool {
    let alg = &ring::digest::SHA256;
    alg.output_len() == 32
}
