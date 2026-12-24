//! Flexible ESPN JSON. Extra keys live in `extras`. Numbers may be i64, u64,
//! f64, or a decimal string. A missing or empty field is `None`, never a
//! silent `0`.

use std::collections::BTreeMap;
use std::fmt::{self, Write as _};
use std::marker::PhantomData;

use serde::de::{self, Deserializer, MapAccess, Visitor};
use serde::Deserialize;
use serde_json::{Map, Value};
use serde_path_to_error::{Path, Segment};
use smol_str::SmolStr;

/// Unknown keys from ESPN, preserved so a server addition does not drop data.
pub type Extras = Map<String, Value>;

#[allow(dead_code)] // referenced as `serde(default = "de::empty_extras")`
pub fn empty_extras() -> Extras {
    Map::new()
}

/// Deserialize any JSON value into `T`, mapping serde errors to [`crate::Error`].
pub fn from_value<'de, T: Deserialize<'de>>(
    value: &'de Value,
    what: &str,
) -> Result<T, crate::Error> {
    // Do not keep serde's message: it quotes the offending value.
    serde_path_to_error::deserialize(value).map_err(|e| {
        let (field, found) = locate(e.path(), value);
        crate::Error::decode_at(what, field, found)
    })
}

/// The failing field as `teams[0].record`, and the JSON type ESPN sent there.
fn locate(path: &Path, root: &Value) -> (String, &'static str) {
    let mut field = String::new();
    let mut at = Some(root);
    for segment in path {
        match segment {
            Segment::Seq { index } => {
                let _ = write!(field, "[{index}]");
                at = at.and_then(|v| v.get(*index));
            }
            Segment::Map { key } => {
                if !field.is_empty() {
                    field.push('.');
                }
                field.push_str(if is_plain_key(key) { key } else { "*" });
                at = at.and_then(|v| v.get(key.as_str()));
            }
            Segment::Enum { .. } | Segment::Unknown => at = None,
        }
    }
    (field, at.map_or("unknown", json_type))
}

/// A key such as a member GUID is data, so it is not named in an error.
fn is_plain_key(key: &str) -> bool {
    !key.is_empty() && key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

fn json_type(v: &Value) -> &'static str {
    match v {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

pub fn opt_i64<'de, D>(d: D) -> Result<Option<i64>, D::Error>
where
    D: Deserializer<'de>,
{
    let v = Option::<Value>::deserialize(d)?;
    match v {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) if s.is_empty() => Ok(None),
        Some(other) => Ok(Some(value_i64(&other).map_err(de::Error::custom)?)),
    }
}

pub fn opt_u32<'de, D>(d: D) -> Result<Option<u32>, D::Error>
where
    D: Deserializer<'de>,
{
    match opt_i64(d)? {
        None => Ok(None),
        Some(n) => u32::try_from(n)
            .map(Some)
            .map_err(|_| de::Error::custom("not a u32")),
    }
}

pub fn opt_u16<'de, D>(d: D) -> Result<Option<u16>, D::Error>
where
    D: Deserializer<'de>,
{
    match opt_i64(d)? {
        None => Ok(None),
        Some(n) => u16::try_from(n)
            .map(Some)
            .map_err(|_| de::Error::custom("not a u16")),
    }
}

pub fn opt_f64<'de, D>(d: D) -> Result<Option<f64>, D::Error>
where
    D: Deserializer<'de>,
{
    let v = Option::<Value>::deserialize(d)?;
    match v {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) if s.is_empty() => Ok(None),
        Some(other) => Ok(Some(value_f64(&other).map_err(de::Error::custom)?)),
    }
}

pub fn opt_bool<'de, D>(d: D) -> Result<Option<bool>, D::Error>
where
    D: Deserializer<'de>,
{
    let v = Option::<Value>::deserialize(d)?;
    match v {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Bool(b)) => Ok(Some(b)),
        Some(_) => Err(de::Error::custom("not a bool")),
    }
}

pub fn opt_smol<'de, D>(d: D) -> Result<Option<SmolStr>, D::Error>
where
    D: Deserializer<'de>,
{
    let v = Option::<Value>::deserialize(d)?;
    match v {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => Ok(Some(SmolStr::new(s))),
        Some(Value::Number(n)) => Ok(Some(SmolStr::new(n.to_string()))),
        Some(_) => Err(de::Error::custom("not a string")),
    }
}

pub fn smol_or_empty<'de, D>(d: D) -> Result<SmolStr, D::Error>
where
    D: Deserializer<'de>,
{
    Ok(opt_smol(d)?.unwrap_or_else(|| SmolStr::new_static("")))
}

/// String-or-number keyed `BTreeMap<i64, V>`. Sibling keys that are not
/// integers are skipped, not a failure.
pub fn i64_map<'de, D, V>(d: D) -> Result<BTreeMap<i64, V>, D::Error>
where
    D: Deserializer<'de>,
    V: Deserialize<'de>,
{
    struct MapVisitor<V>(PhantomData<V>);
    impl<'de, V> Visitor<'de> for MapVisitor<V>
    where
        V: Deserialize<'de>,
    {
        type Value = BTreeMap<i64, V>;
        fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
            f.write_str("an object with integer keys")
        }
        fn visit_map<M: MapAccess<'de>>(self, mut access: M) -> Result<Self::Value, M::Error> {
            let mut out = BTreeMap::new();
            while let Some(key) = access.next_key::<String>()? {
                let value = access.next_value::<V>()?;
                if let Ok(id) = key.parse::<i64>() {
                    out.insert(id, value);
                }
            }
            Ok(out)
        }
        fn visit_none<E>(self) -> Result<Self::Value, E> {
            Ok(BTreeMap::new())
        }
        fn visit_unit<E>(self) -> Result<Self::Value, E> {
            Ok(BTreeMap::new())
        }
    }
    d.deserialize_any(MapVisitor(PhantomData))
}

pub fn value_i64(v: &Value) -> Result<i64, &'static str> {
    match v {
        Value::Number(n) => n
            .as_i64()
            .or_else(|| n.as_u64().and_then(|u| i64::try_from(u).ok()))
            .or_else(|| n.as_f64().map(|f| f as i64))
            .ok_or("value is not a number"),
        Value::String(s) => s
            .parse::<i64>()
            .or_else(|_| s.parse::<f64>().map(|f| f as i64))
            .map_err(|_| "value is not a number"),
        _ => Err("value is not a number"),
    }
}

pub fn value_f64(v: &Value) -> Result<f64, &'static str> {
    match v {
        Value::Number(n) => n
            .as_f64()
            .or_else(|| n.as_i64().map(|i| i as f64))
            .or_else(|| n.as_u64().map(|u| u as f64))
            .ok_or("value is not a number"),
        Value::String(s) => s.parse::<f64>().map_err(|_| "value is not a number"),
        _ => Err("value is not a number"),
    }
}
