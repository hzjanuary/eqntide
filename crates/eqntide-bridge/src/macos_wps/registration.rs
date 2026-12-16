//! Merge managed entries without reserializing unrelated XML nodes.

use super::Addin;
use serde_json::{json, Value};
use std::io;

/// Rewrite only the XML nodes for the selected host and add-in pairs.
pub(super) fn publish(raw: &str, addins: &[Addin], install: bool) -> io::Result<String> {
    let doc = roxmltree::Document::parse(raw).map_err(|_| invalid("Malformed publish.xml"))?;
    let root = doc.root_element();
    if !root.has_tag_name("jsplugins") {
        return Err(invalid("Expected jsplugins in publish.xml"));
    }
    let mut result = raw.to_owned();
    let mut insert = String::new();
    for addin in addins {
        if install {
            insert.push_str(&format!(
                r#"<jsplugin name="{}" type="{}" version="1.0.0" enable="enable_dev" url="{}_1.0.0/"/>"#,
                addin.name, addin.host, addin.name
            ));
        }
    }
    let range = root.range();
    if raw[range.clone()].ends_with("/>") {
        if install {
            result.replace_range(range.end - 2..range.end, &format!(">{insert}</jsplugins>"));
        }
        return Ok(result);
    }
    let end = raw[..range.end]
        .rfind("</")
        .ok_or_else(|| invalid("Missing jsplugins end tag"))?;
    result.insert_str(end, &insert);
    for node in root
        .children()
        .rev()
        .filter(|node| node.has_tag_name("jsplugin"))
    {
        if addins.iter().any(|item| {
            node.attribute("name") == Some(item.name) && node.attribute("type") == Some(item.host)
        }) {
            result.replace_range(node.range(), "");
        }
    }
    Ok(result)
}

/// Preserve third-party entries and any explicit host disable state at startup.
pub(super) fn auth(
    raw: &str,
    addins: &[Addin],
    install: bool,
    startup: bool,
) -> io::Result<String> {
    let mut value: Value = serde_json::from_str(raw.trim_start_matches('\u{feff}'))
        .map_err(|_| invalid("Malformed authaddin.json"))?;
    let root = value
        .as_object_mut()
        .ok_or_else(|| invalid("Expected authaddin.json object"))?;
    for addin in addins {
        if !install && !root.contains_key(addin.host) {
            continue;
        }
        let section = root
            .entry(addin.host)
            .or_insert_with(|| json!({}))
            .as_object_mut()
            .ok_or_else(|| invalid("Invalid WPS host section"))?;
        if startup
            && section
                .get(addin.name)
                .is_some_and(|entry| entry["enable"] == false || entry["isload"] == false)
        {
            continue;
        }
        if !install && !section.contains_key(addin.name) && !section.contains_key("namelist") {
            continue;
        }
        let mut names: Vec<String> = match section.get("namelist") {
            None => Vec::new(),
            Some(Value::String(list)) => list
                .split(|ch: char| ch == ',' || ch == ';' || ch.is_whitespace())
                .filter(|name| !name.is_empty())
                .map(str::to_owned)
                .collect(),
            Some(Value::Array(list)) => list
                .iter()
                .map(|item| {
                    item.as_str()
                        .map(str::to_owned)
                        .ok_or_else(|| invalid("Invalid WPS add-in name"))
                })
                .collect::<io::Result<_>>()?,
            _ => return Err(invalid("Invalid WPS namelist")),
        };
        names.retain(|name| name != addin.name);
        section.remove(addin.name);
        if install {
            names.push(addin.name.into());
            section.insert(
                addin.name.into(),
                json!({"name":addin.name,"enable":true,
                "isload":true,"mode":2,"md5":"","path":format!("{}_1.0.0/",addin.name)}),
            );
        }
        let list = if section.get("namelist").is_some_and(Value::is_array) {
            json!(names)
        } else {
            json!(names.join(","))
        };
        section.insert("namelist".into(), list);
        if section.len() == 1 && names.is_empty() {
            root.remove(addin.host);
        }
    }
    Ok(value.to_string())
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}
