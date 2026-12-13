use crate::expr::util::parse_expr;
use crate::graph::model::{Graph, GraphNode, LinkTarget, NodeState};
use crate::timeline::model::Channels;
use serde_json::Value as Json;
use std::collections::HashMap;

fn build_node_links(node: &Json, index: &HashMap<&str, usize>) -> HashMap<String, LinkTarget> {
    let Some(links) = node.get("links").and_then(Json::as_object) else {
        return HashMap::new();
    };
    links
        .iter()
        .filter_map(|(port, link)| {
            let source_name = link.get("node")?.as_str()?;
            let source = *index.get(source_name)?;
            let out_port = link
                .get("port")
                .and_then(Json::as_str)
                .unwrap_or("out")
                .to_string();
            Some((
                port.clone(),
                LinkTarget {
                    node: source,
                    port: out_port,
                },
            ))
        })
        .collect()
}

fn collect_node_ports(node: &Json, kind: &str) -> Vec<String> {
    let mut ports: Vec<String> = node
        .get("ports")
        .and_then(Json::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    if kind != "property" {
        return ports;
    }
    let Some(links) = node.get("links").and_then(Json::as_object) else {
        return ports;
    };
    for port in links.keys() {
        if !ports.contains(port) {
            ports.push(port.clone());
        }
    }
    ports
}

fn build_graph_node(
    node: &Json,
    index: &HashMap<&str, usize>,
    channels: &mut Channels,
) -> GraphNode {
    let kind = node
        .get("type")
        .and_then(Json::as_str)
        .unwrap_or_default()
        .to_string();
    let consts = node
        .get("inputs")
        .and_then(Json::as_object)
        .cloned()
        .unwrap_or_default();
    let links = build_node_links(node, index);
    let target = node.get("target").and_then(Json::as_str);
    let ports = collect_node_ports(node, &kind);
    let wired: HashMap<String, usize> = match (kind.as_str(), target) {
        ("property", Some(target_name)) => ports
            .iter()
            .map(|port| (port.clone(), channels.register(target_name, port)))
            .collect(),
        _ => HashMap::new(),
    };
    let expr = consts
        .get("expression")
        .and_then(Json::as_str)
        .and_then(|text| parse_expr(text).ok());
    let bool_output = consts.get("output").and_then(Json::as_str) == Some("bool");
    let binding = node.get("input").and_then(Json::as_str).map(str::to_string);
    GraphNode {
        kind,
        consts,
        links,
        binding,
        expr,
        bool_output,
        channels: wired,
    }
}

pub(crate) fn build_graph(json: Option<&Json>, channels: &mut Channels) -> Graph {
    let Some(nodes_map) = json
        .and_then(|graph_json| graph_json.get("nodes"))
        .and_then(Json::as_object)
    else {
        return Graph {
            nodes: Vec::new(),
            state: Vec::new(),
            memo: Vec::new(),
            visiting: Vec::new(),
        };
    };
    let index: HashMap<&str, usize> = nodes_map
        .keys()
        .enumerate()
        .map(|(pos, id)| (id.as_str(), pos))
        .collect();
    let nodes: Vec<GraphNode> = nodes_map
        .values()
        .map(|node| build_graph_node(node, &index, channels))
        .collect();
    let count = nodes.len();
    Graph {
        nodes,
        state: vec![NodeState::Empty; count],
        memo: vec![None; count],
        visiting: vec![false; count],
    }
}
