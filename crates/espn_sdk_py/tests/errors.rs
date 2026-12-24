fn read(path: &str) -> String {
    let path = format!("{}/../{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn every_error_code_is_typed_in_node_and_documented() {
    let core = read("espn_sdk/src/error.rs");
    let start = core.find("pub fn code(").unwrap();
    let end = start + core[start..].find("pub fn status(").unwrap();
    let codes: Vec<&str> = core[start..end]
        .split("=> \"")
        .skip(1)
        .map(|rest| rest.split('"').next().unwrap())
        .collect();
    assert!(codes.len() > 10, "code() not found");
    let node = read("espn_sdk_node/index.d.ts");
    let docs = read("../docs/errors.md");
    for code in &codes {
        assert!(node.contains(&format!("| '{code}'")), "index.d.ts: {code}");
        assert!(docs.contains(&format!("| `{code}` |")), "errors.md: {code}");
    }
    let start = node.find("export type EspnErrorCode").unwrap();
    let listed = node[start..].split("\n\n").next().unwrap();
    assert_eq!(listed.matches("\n  | '").count(), codes.len());
}

#[test]
fn every_player_sort_is_typed_and_documented() {
    let data = read("espn_sdk/data/enums.yaml");
    let start = data.find("player_sort:").unwrap();
    let block = data[start..].split("\n\n").next().unwrap();
    let sorts: Vec<&str> = block
        .split("wire: ")
        .skip(1)
        .map(|rest| rest.split(' ').next().unwrap())
        .collect();
    assert_eq!(sorts.len(), 6);
    let stub = read("espn_sdk_py/python/espn_sdk/types.py");
    let quoted: Vec<String> = sorts.iter().map(|s| format!("\"{s}\"")).collect();
    let literal = format!("PlayerSort = Literal[{}]\n", quoted.join(", "));
    assert!(stub.contains(&literal), "types.py: {literal}");
    let node = read("espn_sdk_node/index.d.ts");
    let variants: Vec<String> = sorts.iter().map(|s| format!("\n  | '{s}'")).collect();
    let union = format!("export type PlayerSort ={}\n", variants.concat());
    assert!(node.contains(&union), "index.d.ts: {union}");
    for path in ["../docs/python.md", "../docs/typescript.md"] {
        let docs = read(path);
        for sort in &quoted {
            assert!(docs.contains(sort), "{path}: {sort}");
        }
    }
}

#[test]
fn every_python_exception_is_registered_and_in_the_stub() {
    let src = read("espn_sdk_py/src/errors.rs");
    let stub = read("espn_sdk_py/python/espn_sdk/_native.pyi");
    let init = read("espn_sdk_py/python/espn_sdk/__init__.py");
    let mut count = 0;
    for line in src.lines().filter(|l| l.starts_with("create_exception!")) {
        let mut names = line.split([',', ')']).map(str::trim).skip(1);
        let (name, base) = (names.next().unwrap(), names.next().unwrap());
        let base = base.strip_prefix("Py").unwrap_or(base);
        assert!(src.contains(&format!("\"{name}\"")), "{name} not added");
        assert_eq!(init.matches(&format!(" {name},")).count(), 1, "{name}");
        assert!(stub.contains(&format!("class {name}({base}):")), "{name}");
        count += 1;
    }
    assert_eq!(count, 9);
}
