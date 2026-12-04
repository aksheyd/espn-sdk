#[test]
fn every_package_ships_the_root_license() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let root = std::fs::read_to_string(format!("{dir}/../../LICENSE")).unwrap();
    for copy in ["espn_sdk", "espn_sdk_py", "espn_sdk_node"] {
        let text = std::fs::read_to_string(format!("{dir}/../{copy}/LICENSE"))
            .unwrap_or_else(|e| panic!("crates/{copy}/LICENSE: {e}"));
        assert_eq!(text, root, "crates/{copy}/LICENSE differs from LICENSE");
    }
}
