#[test]
fn stub_lists_every_python_method() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let src = std::fs::read_to_string(format!("{dir}/src/lib.rs")).unwrap();
    let stub = std::fs::read_to_string(format!("{dir}/espn_sdk.pyi")).unwrap();
    let start = src.find("#[pymethods]").unwrap();
    let end = src[start..]
        .find("\nimpl Client {\n    fn clone_core")
        .unwrap()
        + start;
    let names: Vec<&str> = src[start..end]
        .lines()
        .filter_map(|l| l.trim_start().strip_prefix("fn "))
        .map(|rest| rest.split(['<', '(']).next().unwrap())
        .collect();
    assert!(names.len() > 20, "pymethods block not found");
    let missing: Vec<&&str> = names
        .iter()
        .filter(|n| !stub.contains(&format!("def {n}(")))
        .collect();
    assert!(missing.is_empty(), "missing from espn_sdk.pyi: {missing:?}");
    let stub_defs = stub.matches("def ").count();
    assert_eq!(
        stub_defs,
        names.len(),
        "espn_sdk.pyi lists a method the module lacks"
    );
}
