//! Build a catalog of ESPN routes, Client methods, and public types.
//! Invalid YAML in ../data fails this build.

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::Value;
use syn::{Fields, Item, Visibility};

#[path = "build/catalog.rs"]
mod catalog;

use catalog::methods;

#[derive(Serialize)]
struct Catalog {
    crate_name: &'static str,
    hosts: BTreeMap<String, Value>,
    urls: BTreeMap<String, Value>,
    paging: BTreeMap<String, Value>,
    id_tables: BTreeMap<String, Value>,
    enums: BTreeMap<String, Value>,
    methods: Vec<Method>,
    types: Vec<TypeDoc>,
}

#[derive(Serialize)]
struct Method {
    name: &'static str,
    group: &'static str,
    summary: &'static str,
    auth: &'static str,
    origin: &'static str,
    path: &'static str,
    views: &'static [&'static str],
    params: &'static [Param],
    returns: &'static str,
}

#[derive(Serialize)]
struct Param {
    name: &'static str,
    ty: &'static str,
    required: bool,
}

#[derive(Serialize)]
struct TypeDoc {
    name: String,
    kind: &'static str,
    module: String,
    docs: String,
    fields: Vec<FieldDoc>,
    variants: Vec<String>,
}

#[derive(Serialize)]
struct FieldDoc {
    name: String,
    ty: String,
    docs: String,
}

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let root = manifest.parent().unwrap().join("crates/espn_sdk");
    println!("cargo:rerun-if-changed={}", root.join("data").display());
    println!("cargo:rerun-if-changed={}", root.join("src").display());
    println!(
        "cargo:rerun-if-changed={}",
        manifest.join("build.rs").display()
    );

    let data = root.join("data");
    let catalog = Catalog {
        crate_name: "espn_sdk",
        hosts: yaml_map(&data.join("http.yaml")),
        urls: yaml_map(&data.join("urls.yaml")),
        paging: yaml_map(&data.join("paging.yaml")),
        id_tables: BTreeMap::from([
            ("positions".into(), yaml_value(&data.join("positions.yaml"))),
            (
                "lineup_slots".into(),
                yaml_value(&data.join("lineup_slots.yaml")),
            ),
            ("nfl_teams".into(), yaml_value(&data.join("nfl_teams.yaml"))),
            ("stats".into(), yaml_value(&data.join("stats.yaml"))),
        ]),
        enums: yaml_map(&data.join("enums.yaml")),
        methods: methods(),
        types: types(&root),
    };
    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("catalog.json");
    fs::write(&out, serde_json::to_string_pretty(&catalog).unwrap()).unwrap();
}

fn yaml_value(path: &Path) -> Value {
    let text = fs::read_to_string(path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    let v: serde_yaml::Value =
        serde_yaml::from_str(&text).unwrap_or_else(|e| panic!("parse {}: {e}", path.display()));
    serde_json::to_value(v).unwrap_or_else(|e| panic!("json {}: {e}", path.display()))
}

fn yaml_map(path: &Path) -> BTreeMap<String, Value> {
    match yaml_value(path) {
        Value::Object(map) => map.into_iter().collect(),
        other => panic!("{}: expected a mapping, got {other}", path.display()),
    }
}

fn types(root: &Path) -> Vec<TypeDoc> {
    let mut out = Vec::new();
    let mut files = Vec::new();
    for dir in ["src/payload", "src/models"] {
        for entry in walkdir::WalkDir::new(root.join(dir))
            .into_iter()
            .filter_map(Result::ok)
        {
            let path = entry.path().to_path_buf();
            if path.extension().and_then(|s| s.to_str()) == Some("rs") {
                files.push(path);
            }
        }
    }
    for name in ["position.rs", "nfl_team.rs", "stats.rs", "error.rs"] {
        let path = root.join("src").join(name);
        if path.is_file() {
            files.push(path);
        }
    }
    for path in files {
        let src = fs::read_to_string(&path).unwrap();
        let file =
            syn::parse_file(&src).unwrap_or_else(|e| panic!("parse {}: {e}", path.display()));
        let module = path.strip_prefix(root).unwrap().display().to_string();
        collect_items(&file.items, &module, &mut out);
    }
    out.sort_by(|a, b| a.module.cmp(&b.module).then(a.name.cmp(&b.name)));
    out
}

fn collect_items(items: &[Item], module: &str, out: &mut Vec<TypeDoc>) {
    for item in items {
        match item {
            Item::Struct(s) if is_pub(&s.vis) => {
                let mut fields = Vec::new();
                if let Fields::Named(named) = &s.fields {
                    for f in &named.named {
                        if !is_pub(&f.vis) {
                            continue;
                        }
                        fields.push(FieldDoc {
                            name: f.ident.as_ref().map(|i| i.to_string()).unwrap_or_default(),
                            ty: type_string(&f.ty),
                            docs: docs(&f.attrs),
                        });
                    }
                }
                out.push(TypeDoc {
                    name: s.ident.to_string(),
                    kind: "struct",
                    module: module.to_string(),
                    docs: docs(&s.attrs),
                    fields,
                    variants: Vec::new(),
                });
            }
            Item::Enum(e) if is_pub(&e.vis) => {
                let variants = e.variants.iter().map(|v| v.ident.to_string()).collect();
                out.push(TypeDoc {
                    name: e.ident.to_string(),
                    kind: "enum",
                    module: module.to_string(),
                    docs: docs(&e.attrs),
                    fields: Vec::new(),
                    variants,
                });
            }
            Item::Mod(m) if m.content.is_some() => {
                if let Some((_, items)) = &m.content {
                    collect_items(items, module, out);
                }
            }
            _ => {}
        }
    }
}

fn is_pub(vis: &Visibility) -> bool {
    matches!(vis, Visibility::Public(_))
}

fn docs(attrs: &[syn::Attribute]) -> String {
    let mut lines = Vec::new();
    for attr in attrs {
        if attr.path().is_ident("doc") {
            if let syn::Meta::NameValue(nv) = &attr.meta {
                if let syn::Expr::Lit(syn::ExprLit {
                    lit: syn::Lit::Str(s),
                    ..
                }) = &nv.value
                {
                    lines.push(s.value().trim().to_string());
                }
            }
        }
    }
    lines.join(" ")
}

fn type_string(ty: &syn::Type) -> String {
    use quote::ToTokens;
    ty.to_token_stream()
        .to_string()
        .replace(" :: ", "::")
        .replace(" < ", "<")
        .replace(" >", ">")
        .replace(" , ", ", ")
}
