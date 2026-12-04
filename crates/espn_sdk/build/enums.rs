use std::fmt::Write as _;

use serde::Deserialize;
use serde_json::Value;

use super::as_str_map;

#[derive(Clone, Copy)]
pub(crate) struct IdEnumOpts {
    pub(crate) option_on_zero: bool,
    pub(crate) from_returns_option: bool,
    pub(crate) espn_id_option: bool,
}

#[derive(Deserialize)]
struct IdRow {
    name: String,
    id: i64,
    display: String,
    #[serde(default)]
    also: Vec<i64>,
}

fn parse_id_rows(v: &Value) -> Vec<IdRow> {
    serde_json::from_value(v.clone()).unwrap_or_else(|e| panic!("id rows: {e}"))
}

pub(crate) fn emit_id_enum(s: &mut String, enum_name: &str, v: &Value, opts: IdEnumOpts) {
    let rows = parse_id_rows(v);
    writeln!(s, "#[derive(Clone, Copy, Debug, Display, EnumIter, Eq, Hash, PartialEq, Serialize, Deserialize)]").unwrap();
    writeln!(s, "pub enum {enum_name} {{").unwrap();
    for row in &rows {
        writeln!(s, "    #[strum(to_string = {:?})]", row.display).unwrap();
        writeln!(s, "    {},", row.name).unwrap();
    }
    writeln!(s, "    #[strum(to_string = \"Unknown({{0}})\")]").unwrap();
    writeln!(s, "    Unknown(i64),").unwrap();
    writeln!(s, "}}").unwrap();
    writeln!(s, "impl {enum_name} {{").unwrap();
    if opts.from_returns_option {
        s.push_str("    pub fn from_espn(id: i64) -> Option<Self> {\n");
        s.push_str("        match id {\n");
        if opts.option_on_zero {
            s.push_str("            0 => None,\n");
        }
    } else {
        s.push_str("    pub fn from_espn(id: i64) -> Self {\n");
        s.push_str("        match id {\n");
    }
    for row in &rows {
        let mut ids = vec![row.id];
        ids.extend(&row.also);
        let pat = ids
            .iter()
            .map(|i| i.to_string())
            .collect::<Vec<_>>()
            .join(" | ");
        if opts.from_returns_option {
            writeln!(s, "            {pat} => Some(Self::{}),", row.name).unwrap();
        } else {
            writeln!(s, "            {pat} => Self::{},", row.name).unwrap();
        }
    }
    if opts.from_returns_option {
        s.push_str("            other => Some(Self::Unknown(other)),\n");
    } else {
        s.push_str("            other => Self::Unknown(other),\n");
    }
    s.push_str("        }\n    }\n");

    if opts.espn_id_option {
        s.push_str("    pub const fn espn_id(self) -> Option<i64> {\n");
        s.push_str("        match self {\n");
        for row in &rows {
            writeln!(s, "            Self::{} => Some({}),", row.name, row.id).unwrap();
        }
        s.push_str("            Self::Unknown(id) => Some(id),\n");
        s.push_str("        }\n    }\n");
    } else {
        s.push_str("    pub const fn espn_id(self) -> i64 {\n");
        s.push_str("        match self {\n");
        for row in &rows {
            writeln!(s, "            Self::{} => {},", row.name, row.id).unwrap();
        }
        s.push_str("            Self::Unknown(id) => id,\n");
        s.push_str("        }\n    }\n");
    }

    s.push_str("    pub fn as_cow(self) -> Cow<'static, str> {\n");
    s.push_str("        match self {\n");
    for row in &rows {
        writeln!(
            s,
            "            Self::{} => Cow::Borrowed({:?}),",
            row.name, row.display
        )
        .unwrap();
    }
    s.push_str("            Self::Unknown(id) => Cow::Owned(format!(\"Unknown({id})\")),\n");
    s.push_str("        }\n    }\n");
    s.push_str("}\n\n");
}

pub(crate) fn emit_stats(s: &mut String, v: &Value) {
    let rows = parse_id_rows(v);
    // Receptions: primary id 53, also 41. Dedup names.
    let mut seen = std::collections::BTreeSet::new();
    let mut unique = Vec::new();
    for row in &rows {
        if seen.insert(row.name.clone()) {
            unique.push(row);
        }
    }
    s.push_str("#[derive(Clone, Copy, Debug, Display, EnumIter, Eq, Hash, PartialEq, Serialize, Deserialize)]\n");
    s.push_str("pub enum Stat {\n");
    for row in &unique {
        writeln!(s, "    #[strum(to_string = {:?})]", row.display).unwrap();
        writeln!(s, "    {},", row.name).unwrap();
    }
    s.push_str("    #[strum(to_string = \"Unknown({0})\")]\n");
    s.push_str("    Unknown(i64),\n");
    s.push_str("}\n");
    s.push_str("impl Stat {\n");
    s.push_str("    pub fn from_espn(id: i64) -> Self {\n");
    s.push_str("        match id {\n");
    for row in &rows {
        let mut ids = vec![row.id];
        ids.extend(&row.also);
        let pat = ids
            .iter()
            .map(|i| i.to_string())
            .collect::<Vec<_>>()
            .join(" | ");
        writeln!(s, "            {pat} => Self::{},", row.name).unwrap();
    }
    s.push_str("            other => Self::Unknown(other),\n");
    s.push_str("        }\n    }\n");
    s.push_str("    pub const fn espn_id(self) -> i64 {\n");
    s.push_str("        match self {\n");
    for row in &unique {
        writeln!(s, "            Self::{} => {},", row.name, row.id).unwrap();
    }
    s.push_str("            Self::Unknown(id) => id,\n");
    s.push_str("        }\n    }\n");
    s.push_str("    pub fn as_cow(self) -> Cow<'static, str> {\n");
    s.push_str("        match self {\n");
    for row in &unique {
        writeln!(
            s,
            "            Self::{} => Cow::Borrowed({:?}),",
            row.name, row.display
        )
        .unwrap();
    }
    s.push_str("            Self::Unknown(id) => Cow::Owned(format!(\"Unknown({id})\")),\n");
    s.push_str("        }\n    }\n");
    s.push_str("}\n\n");
}

pub(crate) fn emit_string_enums(s: &mut String, v: &Value) {
    let m = as_str_map(v);
    for (key, spec) in m {
        let enum_name = snake_to_pascal(key);
        let spec = as_str_map(spec);
        let unknown = spec.get("unknown").and_then(Value::as_str);
        let none: Vec<String> = spec
            .get("none")
            .and_then(Value::as_array)
            .map(|a| a.iter().map(|x| x.as_str().unwrap().to_owned()).collect())
            .unwrap_or_default();
        let variants: Vec<(String, String)> = spec
            .get("variants")
            .and_then(Value::as_array)
            .expect("variants")
            .iter()
            .map(|row| {
                let o = as_str_map(row);
                (
                    o.get("name").and_then(Value::as_str).unwrap().to_owned(),
                    o.get("wire").and_then(Value::as_str).unwrap().to_owned(),
                )
            })
            .collect();
        let prefixes: Vec<(String, String)> = spec
            .get("prefixes")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .map(|row| {
                        let o = as_str_map(row);
                        (
                            o.get("name").and_then(Value::as_str).unwrap().to_owned(),
                            o.get("prefix").and_then(Value::as_str).unwrap().to_owned(),
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();

        let returns_option = unknown.is_none();
        s.push_str("#[derive(Clone, Copy, Debug, Display, EnumIter, Eq, Hash, PartialEq, Serialize, Deserialize)]\n");
        writeln!(s, "pub enum {enum_name} {{").unwrap();
        for (name, wire) in &variants {
            writeln!(s, "    #[strum(to_string = {wire:?})]").unwrap();
            writeln!(s, "    {name},").unwrap();
        }
        if unknown.is_some() {
            s.push_str("    #[strum(to_string = \"Unknown\")]\n");
            s.push_str("    Unknown,\n");
        }
        s.push_str("}\n");
        writeln!(s, "impl {enum_name} {{").unwrap();
        if returns_option {
            s.push_str("    pub fn from_espn(s: &str) -> Option<Self> {\n");
        } else {
            s.push_str("    pub fn from_espn(s: &str) -> Self {\n");
        }
        s.push_str("        match s {\n");
        for (name, wire) in &variants {
            if returns_option {
                writeln!(s, "            {wire:?} => Some(Self::{name}),").unwrap();
            } else {
                writeln!(s, "            {wire:?} => Self::{name},").unwrap();
            }
        }
        for n in &none {
            s.push_str(&format!("            {n:?} => None,\n"));
        }
        let bind = if prefixes.is_empty() { "_" } else { "other" };
        if returns_option {
            writeln!(s, "            {bind} => {{").unwrap();
            for (name, prefix) in &prefixes {
                writeln!(
                    s,
                    "                if other.starts_with({prefix:?}) {{ return Some(Self::{name}); }}"
                )
                .unwrap();
            }
            s.push_str("                None\n            }\n");
        } else {
            writeln!(s, "            {bind} => {{").unwrap();
            for (name, prefix) in &prefixes {
                writeln!(
                    s,
                    "                if other.starts_with({prefix:?}) {{ return Self::{name}; }}"
                )
                .unwrap();
            }
            s.push_str("                Self::Unknown\n            }\n");
        }
        s.push_str("        }\n    }\n");
        if unknown.is_some() {
            s.push_str("    pub fn espn_name(self) -> Option<&'static str> {\n");
            s.push_str("        match self {\n");
            s.push_str("            Self::Unknown => None,\n");
            s.push_str("            known => Some(known.wire()),\n");
            s.push_str("        }\n    }\n");
        }
        s.push_str("    pub fn as_cow(self) -> Cow<'static, str> {\n");
        s.push_str("        match self {\n");
        for (name, wire) in &variants {
            writeln!(s, "            Self::{name} => Cow::Borrowed({wire:?}),").unwrap();
        }
        if unknown.is_some() {
            s.push_str("            Self::Unknown => Cow::Borrowed(\"Unknown\"),\n");
        }
        s.push_str("        }\n    }\n");
        s.push_str("    pub fn wire(self) -> &'static str {\n");
        s.push_str("        match self {\n");
        for (name, wire) in &variants {
            writeln!(s, "            Self::{name} => {wire:?},").unwrap();
        }
        if unknown.is_some() {
            s.push_str("            Self::Unknown => \"Unknown\",\n");
        }
        s.push_str("        }\n    }\n");
        s.push_str("}\n\n");
    }
}

fn snake_to_pascal(s: &str) -> String {
    s.split('_')
        .map(|w| {
            let mut c = w.chars();
            match c.next() {
                None => String::new(),
                Some(f) => f.to_ascii_uppercase().to_string() + c.as_str(),
            }
        })
        .collect()
}
