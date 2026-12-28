use std::str::FromStr;

use anyhow::{anyhow, bail};
use mantra_schema::{
    Column, ContentPosition, ContentSpan, FmtHash, Line,
    annotations::{
        Anchor, AnchorKind, Annotations, Item, ItemKind, Region, RegionKind, Trace, TraceKind,
        UnnamedRegionKind,
    },
    product::ProductId,
    requirements::{ReqId, RequirementPk},
};
use serde_json::Map;
use tree_sitter::{Node, Parser, Point, TreeCursor};

use crate::{
    collect::collector::AnnotationCollector,
    traces::variants::{AttributeTraceVariant, FnLikeTraceVariant},
};

#[cfg(test)]
mod tests;

pub struct RustCodeCollector;

impl AnnotationCollector for RustCodeCollector {
    fn collect_relative(content: &str, start_line: Line) -> Result<Annotations, anyhow::Error> {
        let mut annotations = Annotations {
            anchors: Vec::new(),
            regions: Vec::new(),
        };

        let content_bytes = content.as_bytes();
        let mut parser = Parser::new();
        parser.set_language(&tree_sitter_rust::LANGUAGE.into())?;
        let tree = parser
            .parse(content, None)
            .ok_or(anyhow::anyhow!("Failed to parse Rust code"))?;
        let mut cursor = tree.walk();

        let mut reached_innermost_item = false;

        // top down traversal
        loop {
            let go_next_sibling_or_parent = reached_innermost_item || !cursor.goto_first_child();
            if go_next_sibling_or_parent {
                reached_innermost_item = false;

                if goto_next_sibling_or_parent(&mut cursor).is_none() {
                    break;
                }
            }

            let node = cursor.node();
            let node_kind = node.kind();

            if node_kind == "attribute_item"
                && let Some(attribute_node) = node.named_child(0)
            {
                if let Some(name_node) = attribute_node.named_child(0) {
                    if let Some(trace_kind) = get_attrb_macro_trace_kind(&name_node, content_bytes)
                        && let Some(args_node) = attribute_node.named_child(1)
                        && args_node.kind() == "token_tree"
                    {
                        let ids = get_req_ids(&args_node, content_bytes, start_line, false)?;
                        let anchor_span = node_to_content_span(&node, start_line)?;
                        let related_region_span =
                            get_related_region_span(&mut cursor.clone(), start_line);

                        let anchor = Anchor {
                            span: anchor_span,
                            related_region_span,
                            properties: None,
                            kind: AnchorKind::Trace(Trace {
                                ids,
                                kind: trace_kind,
                            }),
                        };

                        annotations.anchors.push(anchor);
                    } else if name_node.utf8_text(content_bytes) == Ok("cfg_attr")
                        && let Some(mut attr_anchors) =
                            parse_cfg_attr_for_anchors(&attribute_node, content_bytes, start_line)?
                    {
                        // Patch in the related region for all detected traces in a `cfg_attr` macro.
                        // All traces have the same related region, because they are set in the same macro.
                        // Patching it in afterwards prevents complex upwards node traversal in case of nested `cfg_attr` constellations.
                        let related_region_span =
                            get_related_region_span(&mut cursor.clone(), start_line);
                        for anchor in &mut attr_anchors {
                            anchor.related_region_span = related_region_span;
                        }

                        annotations.anchors.extend(attr_anchors);
                    }
                }

                reached_innermost_item = true;
            } else if node_kind == "macro_invocation"
                && let Some(name_node) = node.named_child(0)
                && let Some(trace_kind) = get_fn_macro_trace_kind(&name_node, content_bytes)
                && let Some(macro_body) = node.named_child(1)
                && macro_body.kind() == "token_tree"
            {
                add_fn_like_macro_trace(
                    &mut annotations,
                    &node,
                    &macro_body,
                    trace_kind,
                    content_bytes,
                    start_line,
                )?;

                travers_nested_fn_like(
                    &mut annotations,
                    &mut macro_body.walk(),
                    content_bytes,
                    start_line,
                )?;
            } else if node_kind == "macro_invocation" {
                // checks body of unknown fn-like
                travers_nested_fn_like(
                    &mut annotations,
                    &mut node.walk(),
                    content_bytes,
                    start_line,
                )?;
            } else if node_kind.ends_with("_item") {
                // cursor points at the item node, so we are already at the base node
                let item_start_node = get_region_start_node(&mut cursor.clone());

                annotations.regions.push(get_region(
                    item_start_node,
                    node,
                    content_bytes,
                    start_line,
                )?);
            }
        }

        Ok(annotations)
    }
}

fn travers_nested_fn_like(
    annotations: &mut Annotations,
    cursor: &mut TreeCursor,
    content_bytes: &[u8],
    start_line: Line,
) -> Result<(), anyhow::Error> {
    loop {
        let go_next_sibling_or_parent = !cursor.goto_first_child();
        if go_next_sibling_or_parent && goto_next_sibling_or_parent(cursor).is_none() {
            break;
        }

        let node = cursor.node();
        let node_kind = node.kind();

        if node_kind == "identifier"
            && let Some(trace_kind) = get_fn_macro_trace_kind(&node, content_bytes)
            && let Some(exclamation) = node.next_sibling()
            && exclamation.kind() == "!"
            && let Some(macro_body) = exclamation.next_sibling()
            && macro_body.kind() == "token_tree"
        {
            add_fn_like_macro_trace(
                annotations,
                &node,
                &macro_body,
                trace_kind,
                content_bytes,
                start_line,
            )?;
        }
    }

    Ok(())
}

fn add_fn_like_macro_trace(
    annotations: &mut Annotations,
    fn_macro: &Node<'_>,
    macro_body: &Node<'_>,
    trace_kind: TraceKind,
    content_bytes: &[u8],
    start_line: Line,
) -> Result<(), anyhow::Error> {
    let ids = get_req_ids(macro_body, content_bytes, start_line, true)?;
    let fn_macro_span = node_to_content_span(fn_macro, start_line)?;
    let macro_region_start = get_region_start_node(&mut fn_macro.walk());
    let region_span = nodes_to_content_span(&macro_region_start, fn_macro, start_line)?;

    let anchor = Anchor {
        span: fn_macro_span,
        related_region_span: Some(region_span),
        properties: None,
        kind: AnchorKind::Trace(Trace {
            ids,
            kind: trace_kind,
        }),
    };

    let node_hash = Some(FmtHash::new(fn_macro.utf8_text(content_bytes)?));
    let block = Region {
        kind: RegionKind::Unnamed(UnnamedRegionKind::MacroInvocation),
        span: region_span,
        content_hash: node_hash,
    };

    annotations.regions.push(block);
    annotations.anchors.push(anchor);

    Ok(())
}

fn parse_cfg_attr_for_anchors(
    attrb_node: &Node<'_>,
    content_bytes: &[u8],
    start_line: Line,
) -> Result<Option<Vec<Anchor>>, anyhow::Error> {
    match attrb_node.named_child(1) {
        Some(token_tree) => {
            anchor_in_cfg_attr_token_tree(token_tree, content_bytes, start_line, &[])
        }
        None => Ok(None),
    }
}

fn anchor_in_cfg_attr(
    identifier_node: Node<'_>,
    token_tree: Node<'_>,
    content_bytes: &[u8],
    start_line: Line,
    cfg_conditions: &[serde_json::Value],
) -> Result<Option<Vec<Anchor>>, anyhow::Error> {
    if identifier_node.kind() != "identifier" || token_tree.kind() != "token_tree" {
        return Ok(None);
    }

    if let Some(trace_kind) = get_attrb_macro_trace_kind(&identifier_node, content_bytes) {
        if let Ok(ids) = get_req_ids(&token_tree, content_bytes, start_line, false) {
            let mut properties = Map::new();
            properties.insert(
                "cfg_attr".to_string(),
                serde_json::Value::Array(cfg_conditions.to_vec()),
            );

            let anchor_span = node_to_content_span(&identifier_node, start_line)?;

            let anchor = Anchor {
                span: anchor_span,
                related_region_span: None, // will be patched afterwards
                properties: Some(properties),
                kind: AnchorKind::Trace(Trace {
                    ids,
                    kind: trace_kind,
                }),
            };

            Ok(Some(vec![anchor]))
        } else {
            log::warn!(
                "Could not extract requirements from mantra-compatible macro at line {}",
                identifier_node.start_position().row
                    + usize::try_from(start_line).unwrap_or_default()
            );

            Ok(None)
        }
    } else if identifier_node.utf8_text(content_bytes) == Ok("cfg_attr") {
        anchor_in_cfg_attr_token_tree(token_tree, content_bytes, start_line, cfg_conditions)
    } else {
        Ok(None)
    }
}

fn anchor_in_cfg_attr_token_tree(
    token_tree: Node<'_>,
    content_bytes: &[u8],
    start_line: Line,
    cfg_conditions: &[serde_json::Value],
) -> Result<Option<Vec<Anchor>>, anyhow::Error> {
    let mut cursor = token_tree.walk();
    let mut children = token_tree.children(&mut cursor).skip(1).peekable(); // skip initial `(`

    let mut condition = String::new();
    while let Some(node) = children.next()
        && node.kind() != ","
        && let Ok(content) = node.utf8_text(content_bytes)
    {
        condition.push_str(content);
    }

    let mut conditions = cfg_conditions.to_vec();
    conditions.push(serde_json::Value::String(condition.clone()));
    let mut traces = Vec::new();

    loop {
        let next_node = children.next();

        if let Some(ident_node) = next_node
            && ident_node.kind() == "identifier"
            && let Some(inner_token_tree) = children.peek()
            && inner_token_tree.kind() == "token_tree"
        {
            let inner_tree = children.next().expect("Peek succeeded for next node");

            if let Some(inner_traces) = anchor_in_cfg_attr(
                ident_node,
                inner_tree,
                content_bytes,
                start_line,
                &conditions,
            )? {
                traces.extend(inner_traces);
            }
        } else if let Some(node) = next_node
            && node.kind() == ")"
        {
            break;
        } else if next_node.is_none() {
            break;
        }
    }

    if traces.is_empty() {
        Ok(None)
    } else {
        Ok(Some(traces))
    }
}

fn get_region(
    start_node: Node<'_>,
    base_node: Node<'_>,
    content: &[u8],
    start_line: Line,
) -> Result<Region, anyhow::Error> {
    let region_span = ContentSpan::new(
        point_to_content_position(start_node.start_position(), start_line)?,
        Some(point_to_content_position(
            base_node.end_position(),
            start_line,
        )?),
    )?;

    let content_hash = Some(FmtHash::new(&String::from_utf8(
        content[start_node.start_byte()..base_node.end_byte()].to_vec(),
    )?));

    if let Some(item_kind) = get_item_kind(base_node.kind()) {
        let name = base_node
            .child_by_field_name("name")
            .and_then(|n| n.utf8_text(content).ok())
            .unwrap_or("<unknown>")
            .to_string();

        Ok(Region {
            kind: RegionKind::Named(Item {
                idents: None,
                name,
                kind: item_kind,
            }),
            span: region_span,
            content_hash,
        })
    } else {
        let unnamed_kind = get_unnamed_region_kind(base_node.kind());

        Ok(Region {
            kind: RegionKind::Unnamed(unnamed_kind),
            span: region_span,
            content_hash,
        })
    }
}

fn get_item_kind(kind: &str) -> Option<ItemKind> {
    match kind {
        "function_item" => Some(ItemKind::Function),
        "function_signature_item" => Some(ItemKind::FunctionSignature),
        "mod_item" => Some(ItemKind::Module),
        "const_item" => Some(ItemKind::Const),
        "static_item" => Some(ItemKind::Static),
        "struct_item" => Some(ItemKind::Type),
        "enum_item" => Some(ItemKind::Type),
        "union_item" => Some(ItemKind::Type),
        "type_item" => Some(ItemKind::Type),
        "trait_item" => Some(ItemKind::Trait),
        "macro_definition" => Some(ItemKind::Macro),
        "field_declaration" => Some(ItemKind::Field),
        _ => None,
    }
}

fn get_unnamed_region_kind(kind: &str) -> UnnamedRegionKind {
    match kind {
        "block" | "unsafe_block" | "async_block" | "gen_block" | "try_block" | "const_block"
        | "extern_block" | "foreign_mod_item" | "closure_expression" => {
            UnnamedRegionKind::AnonymousBlock
        }
        "if_expression" | "else_clause" | "match_expression" | "match_arm" | "macro_rule" => {
            UnnamedRegionKind::Selection
        }
        "while_expression" | "loop_expression" | "for_expression" => UnnamedRegionKind::Loop,
        "let_declaration" => UnnamedRegionKind::Variable,
        "call_expression" | "method_call_expression" => UnnamedRegionKind::FunctionCall,
        "macro_invocation" => UnnamedRegionKind::MacroInvocation,
        "impl_item" => UnnamedRegionKind::Implementation,
        "use_declaration" | "extern_crate_declaration" => UnnamedRegionKind::Import,
        _ => UnnamedRegionKind::Other,
    }
}

fn get_region_start_node<'n>(cursor_from_base: &mut TreeCursor<'n>) -> Node<'n> {
    let mut prev_node = cursor_from_base.node();

    if !cursor_from_base.goto_previous_sibling() {
        return prev_node;
    }

    let mut curr_node = cursor_from_base.node();

    // bottom -> up traversal
    while decorator_node(&curr_node, &prev_node) {
        if !cursor_from_base.goto_previous_sibling() {
            return curr_node;
        }

        prev_node = curr_node;
        curr_node = cursor_from_base.node();
    }

    prev_node
}

/// Check if the top node might be a decorator for the bottom node.
/// Attribute macros or comments are seen as decorator nodes for other nodes,
/// unless there is a blank line between them.
///
/// **Stacked Decorator Example:**
///
/// ```rust
/// /// Some doc comment decorator of `foo()`.
/// #[req("decorator-as-well")]
/// fn foo() {
///     // ...
/// }
/// ```
///
/// **Unrelated Comments Example:**
///
/// ```rust
/// // Potentially commented code
/// // may span several lines.
/// // Not a decorator for any other node.
///
/// /// Doc comment is a decorator to `foo()`,
/// fn foo() {}
/// ```
fn decorator_node(top_node: &Node<'_>, bottom_node: &Node<'_>) -> bool {
    // check for blank lines between nodes, because even though Rust technically allows it,
    // there is otherwise no reliable way to detect commented code above a region.
    bottom_node.start_position().row - top_node.end_position().row <= 1
        && possible_decorator_node(top_node)
}

fn possible_decorator_node(node: &Node<'_>) -> bool {
    node.kind() == "attribute_item" || node.kind().ends_with("comment")
}

fn get_related_region_span<'n>(
    cursor_from_trace: &mut TreeCursor<'n>,
    start_line: Line,
) -> Option<ContentSpan> {
    let base_node = get_related_base_node(cursor_from_trace)?;
    let start_node = get_region_start_node(&mut base_node.walk());

    nodes_to_content_span(&start_node, &base_node, start_line).ok()
}

fn get_related_base_node<'n>(cursor_from_trace: &mut TreeCursor<'n>) -> Option<Node<'n>> {
    let trace_node = cursor_from_trace.node();

    if !cursor_from_trace.goto_next_sibling() {
        return None;
    }

    let mut prev_node = trace_node;
    let mut curr_node = cursor_from_trace.node();

    // top -> down traversal
    while decorator_node(&prev_node, &curr_node) {
        if !cursor_from_trace.goto_next_sibling() {
            return None;
        }

        prev_node = curr_node;
        curr_node = cursor_from_trace.node();
    }

    // must have been a blank line between an anchor and a possible region.
    if possible_decorator_node(&curr_node) {
        None
    } else {
        Some(curr_node)
    }
}

// Note: temporary fn before moving to custom parser
fn get_req_ids(
    args_node: &Node<'_>,
    content: &[u8],
    start_line: Line,
    fn_like: bool,
) -> Result<Vec<RequirementPk>, anyhow::Error> {
    let line = args_node.start_position().row + start_line.try_into().unwrap_or(0);

    if args_node.has_error() {
        bail!("Mantra trace at line '{line}' has syntax error");
    }

    let mut ids = Vec::new();

    let mut cursor = args_node.walk();
    let mut expected_kinds: &[&str] = &["("];
    let mut reached_end = false;

    for child in args_node.children(&mut cursor) {
        if expected_kinds.contains(&child.kind()) {
            if child.kind() == "token_tree" {
                let req_pk = get_req_pk(&child, content, start_line)?;
                ids.push(req_pk);
                expected_kinds = &[","];
            } else if child.kind() == "string_literal"
                && let Some(content_node) = child.named_child(0)
                && let Ok(id) = content_node.utf8_text(content)
            {
                ids.push(RequirementPk {
                    id: ReqId::from_str(id)?,
                    product_id: None,
                });
                expected_kinds = &[","];
            } else {
                expected_kinds = &["string_literal", "token_tree"];
            }
        } else if child.kind() == ")" || (child.kind() == "=>" && fn_like) {
            // Note: ")" is end of a simple macro and "=>" marks start of code block in fn-like macros
            reached_end = true;
            break;
        } else {
            bail!(
                "Mantra trace at line '{line}' must only consist of comma separated string literals or objects with fields 'id' and 'product_id'!"
            );
        }
    }

    if !reached_end {
        bail!("Mantra trace at line '{line}' is incomplete!");
    }

    Ok(ids)
}

fn get_req_pk(
    tree_node: &Node<'_>,
    content: &[u8],
    _start_line: Line,
) -> Result<RequirementPk, anyhow::Error> {
    const ID_IDENT: &str = "id";
    const PRODUCT_ID_IDENT: &str = "product_id";

    let mut id = None;
    let mut product_id = None;

    let mut cursor = tree_node.walk();
    let mut children = tree_node.children(&mut cursor);
    let curly_open = children.next().ok_or(anyhow!(
        "Expected '{{' as start of a requirement trace using the explicit object notation."
    ))?;

    if curly_open.kind() != "{" {
        bail!("Expected '{{' as start of a requirement trace using the explicit object notation.")
    }

    let first_field = children.next().ok_or(anyhow!(
        "Expected first field of a requirement trace using the explicit object notation."
    ))?;
    let first_field_separator = children.next().ok_or(anyhow!(
        "Expected field separator ':' of a requirement trace using the explicit object notation."
    ))?;

    if first_field_separator.kind() != ":" {
        bail!(
            "Expected field separator ':' of a requirement trace using the explicit object notation."
        );
    }

    let first_field_value = children.next().ok_or(anyhow!(
        "Expected field value of a requirement trace using the explicit object notation."
    ))?;

    let resolved_first_ident = if first_field.kind() == "identifier"
        && let Ok(ident) = first_field.utf8_text(content)
    {
        ident
    } else if first_field.kind() == "string_literal"
        && let Some(content_node) = first_field.named_child(0)
        && let Ok(key) = content_node.utf8_text(content)
    {
        key
    } else {
        bail!(
            "Expected either '{}' or '{}' as keys",
            ID_IDENT,
            PRODUCT_ID_IDENT
        )
    };

    if resolved_first_ident != ID_IDENT && resolved_first_ident != PRODUCT_ID_IDENT {
        bail!(
            "Found field '{}'. Allowed fields are '{}' and '{}'",
            resolved_first_ident,
            ID_IDENT,
            PRODUCT_ID_IDENT,
        );
    }

    if first_field_value.kind() != "string_literal" {
        bail!(
            "Expected string literal as value for field '{}' of a requirement trace using the explicit object notation.",
            resolved_first_ident
        );
    }

    let first_field_value_content = first_field_value
        .named_child(0)
        .ok_or(anyhow!("Expected string value"))?;
    let first_value = first_field_value_content.utf8_text(content)?;

    if resolved_first_ident == ID_IDENT {
        id = Some(ReqId::from_str(first_value)?);
    } else if resolved_first_ident == PRODUCT_ID_IDENT {
        product_id = Some(ProductId::from_str(first_value)?);
    }

    let mut next_child = children
        .next()
        .ok_or(anyhow!("Expected ',' or closing '}}'"))?;

    if next_child.kind() == "," {
        next_child = children
            .next()
            .ok_or(anyhow!("Expected identifier or closing '}}'"))?;

        if next_child.kind() == "identifier" || next_child.kind() == "string_literal" {
            let resolved_second_ident = if first_field.kind() == "identifier"
                && let Ok(ident) = next_child.utf8_text(content)
            {
                ident
            } else if next_child.kind() == "string_literal"
                && let Some(content_node) = next_child.named_child(0)
                && let Ok(key) = content_node.utf8_text(content)
            {
                key
            } else {
                bail!("Failed to extract the second key");
            };

            let second_field_separator = children.next().ok_or(anyhow!(
                "Expected field separator ':' of a requirement trace using the explicit object notation."
            ))?;

            if second_field_separator.kind() != ":" {
                bail!(
                    "Expected field separator ':' of a requirement trace using the explicit object notation."
                );
            }

            let second_field_value = children.next().ok_or(anyhow!(
                "Expected field value of a requirement trace using the explicit object notation."
            ))?;

            if second_field_value.kind() != "string_literal" {
                bail!(
                    "Expected string literal as value for field '{}' of a requirement trace using the explicit object notation.",
                    resolved_second_ident
                );
            }

            let second_field_value_content = second_field_value
                .named_child(0)
                .ok_or(anyhow!("Expected string value"))?;
            let second_value = second_field_value_content.utf8_text(content)?;

            if resolved_second_ident == ID_IDENT {
                if id.is_some() {
                    bail!("Duplicate field '{}'", ID_IDENT);
                } else {
                    id = Some(ReqId::from_str(second_value)?);
                }
            } else if resolved_second_ident == PRODUCT_ID_IDENT {
                if product_id.is_some() {
                    bail!("Duplicate field '{}'", PRODUCT_ID_IDENT);
                } else {
                    product_id = Some(ProductId::from_str(second_value)?);
                }
            }

            next_child = children
                .next()
                .ok_or(anyhow!("Expected either ',' or '}}'"))?;

            if next_child.kind() == "," {
                next_child = children.next().ok_or(anyhow!("Expected '}}'"))?;
            }
        }
    }

    if next_child.kind() != "}" {
        bail!("Expected closing '}}'");
    }

    if children.next().is_some() {
        bail!("Expected no more tokens after closing '}}'");
    }

    Ok(RequirementPk {
        id: id.ok_or_else(|| {
            anyhow!(
                "Missing field '{}' for the explicit requirement trace object notation",
                ID_IDENT
            )
        })?,
        product_id,
    })
}

fn get_attrb_macro_trace_kind(node: &Node<'_>, content: &[u8]) -> Option<TraceKind> {
    let ident_node = get_ident_node(node)?;
    let macro_name = ident_node.utf8_text(content).ok()?;

    Some(AttributeTraceVariant::from_str(macro_name).ok()?.into())
}

fn get_fn_macro_trace_kind(node: &Node<'_>, content: &[u8]) -> Option<TraceKind> {
    let ident_node = get_ident_node(node)?;
    let macro_name = ident_node.utf8_text(content).ok()?;

    Some(FnLikeTraceVariant::from_str(macro_name).ok()?.into())
}

fn get_ident_node<'a>(node: &Node<'a>) -> Option<Node<'a>> {
    if node.kind() == "identifier" {
        Some(*node)
    } else if node.kind() == "scoped_identifier" {
        node.named_child(1)
    } else {
        None
    }
}

fn goto_next_sibling_or_parent(cursor: &mut TreeCursor<'_>) -> Option<()> {
    let has_sibling = cursor.goto_next_sibling();
    if !has_sibling {
        let mut has_next_upper = false;

        while !has_next_upper {
            if !cursor.goto_parent() {
                return None;
            }

            has_next_upper = cursor.goto_next_sibling();
        }
    }

    Some(())
}

fn node_to_content_span(node: &Node<'_>, start_line: Line) -> Result<ContentSpan, anyhow::Error> {
    let start = point_to_content_position(node.start_position(), start_line)?;
    let end = point_to_content_position(node.end_position(), start_line)?;

    Ok(ContentSpan::new(start, Some(end))?)
}

fn point_to_content_position(
    point: Point,
    start_line: Line,
) -> Result<ContentPosition, anyhow::Error> {
    let point_line: Line = point.row.try_into()?;
    let line: Line = start_line + point_line;
    let column: Column = point.column.try_into()?;
    Ok(ContentPosition::new(line, Some(column))?)
}

fn nodes_to_content_span(
    start_node: &Node<'_>,
    base_node: &Node<'_>,
    start_line: Line,
) -> Result<ContentSpan, anyhow::Error> {
    let span = ContentSpan::new(
        point_to_content_position(start_node.start_position(), start_line)?,
        Some(point_to_content_position(
            base_node.end_position(),
            start_line,
        )?),
    )?;

    Ok(span)
}
