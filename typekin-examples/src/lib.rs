const _: () = {
    if option_env!("CARGO_PRIMARY_PACKAGE").is_none() {
        panic!("typekin-examples is not a library; depend on typekin instead");
    }
};
