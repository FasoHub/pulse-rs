use fasohub_pulse::info;

#[test]
fn exposes_public_package_info() {
    let meta = info();
    assert_eq!(meta.name, "fasohub-pulse");
    assert_eq!(meta.target, "laravel-rust");
}
