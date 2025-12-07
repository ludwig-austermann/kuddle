use wasm_minimal_protocol::*;
use kdl::{KdlDocument, KdlEntry, KdlNode};
use ciborium::ser::into_writer;

use crate::common::{Literal, parse_value, kdl_error_pretty};

initiate_protocol!();

#[derive(serde::Serialize, Debug)]
struct Entry {
    name: Option<String>,
    r#type: Option<String>,
    value: Literal,
}

#[derive(serde::Serialize, Debug)]
struct Node {
    name: String,
    r#type: Option<String>,

    entries: Vec<Entry>,
    children: Vec<Node>
}

fn parse_entry(entry: &KdlEntry) -> Entry {
    Entry {
        name: entry.name().map(|name| name.to_string()),
        r#type: entry.ty().map(|ty| ty.to_string()),
        value: parse_value(entry.value())
    }
}

fn parse_node(node: &KdlNode) -> Node {
    let node_name = node.name().to_string();
    let node_type = node.ty().map(ToString::to_string);
    let node_entries = node.entries().iter().map(parse_entry).collect();
    let node_children = node.iter_children().map(parse_node).collect();

    Node {
        name: node_name,
        r#type: node_type,
        entries: node_entries,
        children: node_children,
    }
}

#[wasm_func]
pub(crate) fn parse_doc(doc: &[u8]) -> Result<Vec<u8>, String> {
    let doc = KdlDocument::parse(
        str::from_utf8(doc).map_err(|_| "Passed string is not valid utf-8.".to_string())?
    ).map_err(kdl_error_pretty)?;

    let mut out = Vec::new();
    let nodes: Vec<Node> = doc.nodes().iter().map(parse_node).collect();
    into_writer(&nodes, &mut out).unwrap();

    Ok(out)
}