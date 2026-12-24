#[test]
fn stub_lists_every_python_method() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let src = std::fs::read_to_string(format!("{dir}/src/lib.rs")).unwrap();
    let stub = std::fs::read_to_string(format!("{dir}/python/espn_sdk/_native.pyi")).unwrap();
    let models = std::fs::read_to_string(format!("{dir}/src/models.rs")).unwrap();
    let names: Vec<&str> = [src.as_str(), models.as_str()]
        .into_iter()
        .flat_map(|text| {
            let start = text.find("#[pymethods]").unwrap();
            let block = &text[start..];
            let end = block.find("\n}\n").unwrap();
            block[..end].lines()
        })
        .filter_map(|l| l.trim_start().strip_prefix("fn "))
        .map(|rest| rest.split(['<', '(']).next().unwrap())
        .collect();
    assert!(names.len() > 40, "pymethods block not found");
    let missing: Vec<&&str> = names
        .iter()
        .filter(|n| !stub.contains(&format!("def {n}(")))
        .collect();
    assert!(missing.is_empty(), "missing from _native.pyi: {missing:?}");
    let stub_defs = stub.matches("def ").count();
    assert_eq!(
        stub_defs,
        names.len(),
        "_native.pyi lists a method the module lacks"
    );
}
