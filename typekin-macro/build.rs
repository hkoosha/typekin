fn main() {
    const SWITCH: &str = "TYPEKIN_NO_UNSAFE";
    println!("cargo:rerun-if-env-changed={SWITCH}");
    println!("cargo:rustc-check-cfg=cfg(typekin_no_unsafe)");
    if let Some(value) = std::env::var_os(SWITCH) {
        assert_eq!(
            value, "1",
            "switch must be unset or have the exact value of `1`: {SWITCH}={value:?}"
        );
        println!("cargo:rustc-cfg=typekin_no_unsafe");
    }
}
