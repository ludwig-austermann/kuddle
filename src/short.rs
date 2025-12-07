use std::collections::HashMap;

use wasm_minimal_protocol::*;
use kdl::{KdlDocument, KdlNode};
use ciborium::ser::into_writer;

use crate::common::{Literal, kdl_error_pretty, parse_value};

initiate_protocol!();

#[derive(serde::Serialize, Debug)]
struct Node {
    name: String,

    arguments: Vec<Literal>,
    properties: HashMap<String, Literal>,
    children: Vec<Node>
}

fn parse_node(node: &KdlNode) -> Node {
    let node_name = node.name().to_string();
    let (node_arguments, node_properties): (Vec<_>, Vec<_>) = node.entries().iter().partition(|e| e.name().is_none());
    let node_arguments = node_arguments.into_iter().map(|e| parse_value(e.value())).collect();
    let node_properties = node_properties.into_iter().map(|e| (e.name().unwrap().to_string(), parse_value(e.value()))).collect();
    let node_children = node.iter_children().map(parse_node).collect();

    Node {
        name: node_name,
        arguments: node_arguments,
        properties: node_properties,
        children: node_children,
    }
}

#[wasm_func]
pub(crate) fn parse_doc_short(doc: &[u8]) -> Result<Vec<u8>, String> {
    let doc = KdlDocument::parse(
        str::from_utf8(doc).map_err(|_| "Passed string is not valid utf-8.".to_string())?
    ).map_err(kdl_error_pretty)?;

    let mut out = Vec::new();
    let nodes: Vec<Node> = doc.nodes().iter().map(parse_node).collect();
    into_writer(&nodes, &mut out).unwrap();

    Ok(out)
}