//! The order the tables are written in: a table after the tables its keys point
//! at (`topologicalSort`).

use std::collections::{HashMap, HashSet, VecDeque};

use super::create::{is_many_to_many, tables_by_id};
use crate::schema::{SchemaRelationship, SchemaTable};

/// The tables, each after the tables that its relations take as their source;
/// the tables a cycle keeps out of the order follow, in their own order.
///
/// It is Kahn's algorithm over `Map`s, whose entries stay in the order they were
/// first added: a relation to an id that no table has gives that id an entry
/// too, and it holds up nothing it is not the target of.
pub(super) fn sorted<'a>(
    tables: &'a [SchemaTable],
    relationships: &'a [SchemaRelationship],
) -> Vec<&'a SchemaTable> {
    let by_id = tables_by_id(tables);
    let mut order: Vec<&str> = Vec::new();
    let mut degree: HashMap<&str, i64> = HashMap::new();
    let mut adjacency: HashMap<&str, Vec<&str>> = HashMap::new();
    for table in tables {
        let id = table.id.as_str();
        if degree.insert(id, 0).is_none() {
            order.push(id);
        }
        adjacency.insert(id, Vec::new());
    }
    for relation in relationships.iter().filter(|r| !is_many_to_many(r)) {
        let target = relation.target_table_id.as_str();
        if let Some(after) = adjacency.get_mut(relation.source_table_id.as_str()) {
            after.push(target);
        }
        let count = degree.entry(target).or_insert_with(|| {
            order.push(target);
            0
        });
        *count += 1;
    }

    let mut queue: VecDeque<&str> = order
        .iter()
        .copied()
        .filter(|id| degree.get(id) == Some(&0))
        .collect();
    let mut result: Vec<&SchemaTable> = Vec::new();
    while let Some(current) = queue.pop_front() {
        result.extend(by_id.get(current));
        for &next in adjacency.get(current).map_or(&[][..], Vec::as_slice) {
            let left = degree.get(next).copied().unwrap_or(1) - 1;
            degree.insert(next, left);
            if left == 0 {
                queue.push_back(next);
            }
        }
    }

    let mut placed: HashSet<&str> = result.iter().map(|t| t.id.as_str()).collect();
    for table in tables {
        if placed.insert(table.id.as_str()) {
            result.push(table);
        }
    }
    result
}
