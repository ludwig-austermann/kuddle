use kdl::{KdlError, KdlValue};

#[derive(serde::Serialize, Debug)]
#[serde(untagged)]
pub enum Literal {
    String(String),
    Integer(i64),
    Float(f64),
    Bool(bool),
    Null
}

pub fn parse_value(value: &KdlValue) -> Literal {
    match value {
        KdlValue::Null => Literal::Null,
        KdlValue::Float(f) => Literal::Float(*f),
        KdlValue::Integer(i) => Literal::Integer(*i as i64),
        KdlValue::String(s) => Literal::String(s.clone()),
        KdlValue::Bool(b) => Literal::Bool(*b),
    }
}

pub fn kdl_error_pretty(e: KdlError) -> String {
    let diagnostic_pretty = e.diagnostics.iter().map(|d| format!(
        "- [{}:{}] {}:\n\t{}",
        d.span.offset(),
        d.span.offset() + d.span.len(),
        d.message.clone().unwrap_or("".to_string()),
        d.input.to_string(),
    )).collect::<Vec<_>>().join("\n");
    format!("Failed to parse kdl file:\n{}", diagnostic_pretty)
}