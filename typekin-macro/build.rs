fn main() {
    const SWITCH: &str = "TYPEKIN_NO_UNSAFE";
    println!("cargo:rerun-if-env-changed={SWITCH}");
    println!("cargo:rustc-check-cfg=cfg(typekin_no_unsafe)");
    if let Some(value) = std::env::var_os(SWITCH) {
        assert!(value == "1", "{SWITCH} must be unset or 1, got {value:?}",);
        println!("cargo:rustc-cfg=typekin_no_unsafe");
    }
}
