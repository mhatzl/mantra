use std::str::FromStr;

use anyhow::{Context, anyhow, bail};
use comrak::{
    Node,
    nodes::{LineColumn, ListType, NodeValue},
};
use mantra_schema::{
    Properties, SCHEMA_VERSION,
    media_type::MediaType,
    product::ProductId,
    requirements::{ReqId, Requirement, RequirementRelation, RequirementSchema},
};

use crate::cmd::collect::{
    collector::CollectableFile,
    markup::{Frontmatter, MD_FRONTMATTER_DELIMITER},
    requirements::markup::markdown::origin::{BaseOrigin, RequirementOrigin},
};

#[cfg(test)]
mod tests;

pub mod origin {
    use mantra_schema::path::RelativePathBuf;

    #[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct BaseOrigin {
        pub file: RelativePathBuf,
    }

    impl BaseOrigin {
        pub fn to_value(self) -> Result<serde_json::Value, serde_json::Error> {
            serde_json::to_value(self)
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct RequirementOrigin {
        pub line: usize,
    }

    impl RequirementOrigin {
        pub fn to_value(self) -> Result<serde_json::Value, serde_json::Error> {
            serde_json::to_value(self)
        }
    }
}

/// Byte-offset index over the original Markdown source.
///
/// Comrak's `sourcepos` values are 1-based line numbers and 1-based UTF-8 bytec olumns,
/// where `line_offsets[i]` is the byte offset of line `i + 1`.
/// A node's original source text is exactly `source[start..=end]` with
/// `start = line_offsets[start.line - 1] + start.column - 1` and
/// `end   = line_offsets[end.line - 1] + end.column - 1`
/// (both columns are 1-based byte columns; `end.column` points at the node's
/// last byte, which `..=` includes). This allows slicing the original source
/// out of the document instead of re-formatting the AST.
struct SourceIndex {
    line_offsets: Vec<usize>,
}

impl SourceIndex {
    fn new(source: &str) -> Self {
        let mut line_offsets = vec![0];
        for (i, b) in source.bytes().enumerate() {
            if b == b'\n' {
                line_offsets.push(i + 1);
            }
        }
        Self { line_offsets }
    }

    /// Byte offset of the 1-based `line` / byte `column`.
    fn offset(&self, line: usize, column: usize) -> Option<usize> {
        let line_start = *self.line_offsets.get(line.checked_sub(1)?)?;
        line_start.checked_add(column.checked_sub(1)?)
    }

    /// The original source between `start` and `end` (both inclusive).
    fn slice<'a>(&self, source: &'a str, start: &LineColumn, end: &LineColumn) -> Option<&'a str> {
        let start = self.offset(start.line, start.column)?;
        // `end.column` is the 1-based column of the node's last byte, so
        // `offset` yields its 0-based byte index and `..=` includes that byte.
        let end = self.offset(end.line, end.column)?;
        source.get(start..=end)
    }

    /// The original source from the start of the first node to the end of the last node.
    fn slice_nodes<'a>(&self, source: &'a str, nodes: &[Node<'_>]) -> Option<&'a str> {
        let first = nodes.first()?;
        let last = nodes.last()?;
        self.slice(
            source,
            &first.data().sourcepos.start,
            &last.data().sourcepos.end,
        )
    }
}

pub fn collect_requirements(
    product_id: &ProductId,
    file: &CollectableFile,
) -> Result<Option<RequirementSchema>, anyhow::Error> {
    let arena = comrak::Arena::default();
    let mut comrak_options = comrak::Options::default();
    comrak_options.extension.front_matter_delimiter = Some(MD_FRONTMATTER_DELIMITER.to_owned());

    let root_node = comrak::parse_document(&arena, file.content, &comrak_options);

    if root_node.data().value != NodeValue::Document {
        return Err(anyhow::anyhow!("Expected Markdown root to be a document"));
    }

    let mut top_nodes = root_node.children().peekable();

    let peeked_child = top_nodes.peek();

    let (properties, origin) = if let Some(peeked_node) = peeked_child
        && let NodeValue::FrontMatter(frontmatter_content) = &peeked_node.data().value
    {
        let _ = top_nodes.next();
        let frontmatter = resolve_frontmatter(frontmatter_content)?;

        if let Some(pid) = frontmatter.product_id
            && &pid != product_id
        {
            log::info!(
                "Found explicit product ID that differs to current. Skipping requirement collection in file '{}'.",
                file.filepath
            );

            return Ok(None);
        }

        let origin = if frontmatter.origin.is_some() {
            frontmatter.origin
        } else {
            Some(
                BaseOrigin {
                    file: file.filepath.clone(),
                }
                .to_value()?,
            )
        };

        (frontmatter.properties, origin)
    } else {
        (
            None,
            Some(
                BaseOrigin {
                    file: file.filepath.clone(),
                }
                .to_value()?,
            ),
        )
    };

    let source_index = SourceIndex::new(file.content);
    let requirements = extract_requirements(top_nodes, file.content, &source_index)?;

    if requirements.is_empty() {
        Ok(None)
    } else {
        Ok(Some(RequirementSchema {
            schema_version: Some(SCHEMA_VERSION.to_string()),
            product_id: Some(product_id.clone()),
            requirements,
            properties,
            origin,
            media_type: Some(MediaType::from_ext("md")),
        }))
    }
}

fn resolve_frontmatter(content: &str) -> Result<Frontmatter, anyhow::Error> {
    let content = content.replacen(MD_FRONTMATTER_DELIMITER, "{", 1);
    let (content, _) = content
        .rsplit_once(MD_FRONTMATTER_DELIMITER)
        .ok_or(anyhow!("Expected closing frontmatter delimiter"))?;
    let mut content = content.to_string();
    content.push('}');

    Ok(json5::from_str(&content)?)
}

fn extract_requirements(
    mut top_nodes: std::iter::Peekable<
        comrak::arena_tree::Children<'_, std::cell::RefCell<comrak::nodes::Ast>>,
    >,
    source: &str,
    source_index: &SourceIndex,
) -> Result<Vec<Requirement>, anyhow::Error> {
    while top_nodes
        .peek()
        .map(|n| !matches!(n.data().value, NodeValue::Heading(_)))
        .unwrap_or(false)
    {
        let _ = top_nodes.next();
    }

    let mut requirements = Vec::new();

    while let Some(node) = top_nodes.next() {
        let line = node.data().sourcepos.start.line;

        if matches!(node.data().value, NodeValue::Heading(_))
            && let Some(req_heading) = extract_requirement_heading(node, source, source_index)
                .with_context(|| {
                    format!("Failed extracting a requirement heading at line '{line}'")
                })?
        {
            let mut requirement = Requirement::new_minimal(
                req_heading.id,
                req_heading.title,
                RequirementOrigin { line }.to_value()?,
            );

            fill_req_body(&mut requirement, &mut top_nodes, source, source_index).with_context(|| {
                format!("Failed to parse the requirement body for the requirement '{}' defined at line '{}'", requirement.id, line)
            })?;

            requirements.push(requirement);
        } else {
            log::debug!(
                "Ignoring section outside a requirement definition starting at line '{}'",
                line
            );

            while top_nodes
                .peek()
                .map(|n| !matches!(n.data().value, NodeValue::Heading(_)))
                .unwrap_or(false)
            {
                let _ = top_nodes.next();
            }
        }
    }

    Ok(requirements)
}

fn starts_with_metadata_entry(node: Node) -> bool {
    if let Some(item) = node.first_child()
        && let Some(paragraph) = item.first_child()
        && matches!(paragraph.data().value, NodeValue::Paragraph)
        && let Some(first_child) = paragraph.first_child()
    {
        match &first_child.data().value {
            NodeValue::Text(_) => flattened_content(paragraph.children()).contains(':'),
            NodeValue::Strong => first_child.first_child().is_some_and(|key_node| {
                matches!(
                    &key_node.data().value,
                    NodeValue::Text(key_text)
                        if key_text.split_once(':').is_some_and(|(_, suffix)| suffix.is_empty())
                )
            }),
            _ => false,
        }
    } else {
        false
    }
}

struct RequirementHeading {
    id: ReqId,
    title: String,
}

fn extract_requirement_heading(
    heading_node: Node,
    source: &str,
    source_index: &SourceIndex,
) -> Result<Option<RequirementHeading>, anyhow::Error> {
    let line = heading_node.data().sourcepos.start.line;
    let mut children = heading_node.children();
    let first_child = children.next();

    if let Some(req_id_part) = first_child
        && let NodeValue::Code(enclosed_id) = &req_id_part.data().value
    {
        let req_id = ReqId::from_str(&enclosed_id.literal)?;

        let title_nodes: Vec<_> = children.collect();
        let title_part = source_index
            .slice_nodes(source, &title_nodes)
            .unwrap_or_default();

        let trimmed = title_part.trim();

        if let Some(title) = trimmed.strip_prefix(":") {
            if trimmed != title_part.trim_end() {
                log::warn!("Remove space before ':' in requirement heading at line '{line}'");
            }
            if !title.starts_with(' ') {
                log::warn!(
                    "A whitespace should be set between the separator ':' and requirement title at line '{line}'"
                )
            }

            let title = title.trim();

            if title.is_empty() {
                bail!("Missing title after ':' for the requirement definition");
            }

            return Ok(Some(RequirementHeading {
                id: req_id,
                title: title.to_string(),
            }));
        } else {
            bail!("Missing title separator ':' after requirement ID");
        }
    }

    Ok(None)
}

fn fill_req_body(
    requirement: &mut Requirement,
    top_nodes: &mut std::iter::Peekable<
        comrak::arena_tree::Children<'_, std::cell::RefCell<comrak::nodes::Ast>>,
    >,
    source: &str,
    source_index: &SourceIndex,
) -> Result<(), anyhow::Error> {
    let peeked_node = top_nodes.peek();

    if peeked_node
        .map(|n| {
            if let NodeValue::List(list) = &n.data().value
                && list.list_type == ListType::Bullet
            {
                true
            } else {
                false
            }
        })
        .unwrap_or(false)
    {
        let node = top_nodes
            .next()
            .expect("Peek above ensures that there is a node");
        let children = node.children().peekable();

        let req_fields: ReqFields = extract_req_fields(children, source, source_index)
            .context("Failed to extract requirement fields from the bullet list")?;

        requirement.deprecated = req_fields.deprecated;
        requirement.exclude = req_fields.exclude;
        requirement.manual_verification = req_fields.manual_verification;
        requirement.optional = req_fields.optional;
        requirement.parents = req_fields.parents;
        requirement.children = req_fields.children;
        requirement.properties = req_fields.properties;
        requirement.replaces = req_fields.replaces;
        requirement.kind = req_fields.kind;
        requirement.draft = req_fields.draft;
    }

    let mut body_nodes: Vec<Node> = Vec::new();

    while let Some(peeked) = top_nodes.peek()
        && (!matches!(peeked.data().value, NodeValue::Heading(_))
            || extract_requirement_heading(peeked, source, source_index)
                .ok()
                .flatten()
                .is_none())
    {
        let next = top_nodes
            .next()
            .expect("Peek above ensures that there is a node");

        body_nodes.push(next);
    }

    // Slice the original source from the first to the last body node, so that
    // blank lines between blocks and code blocks are preserved as written.
    requirement.description = source_index
        .slice_nodes(source, &body_nodes)
        .map(str::to_string);

    Ok(())
}

fn extract_leading_metadata(
    top_nodes: &mut std::iter::Peekable<
        comrak::arena_tree::Children<'_, std::cell::RefCell<comrak::nodes::Ast>>,
    >,
) -> Result<Option<ReqFields>, anyhow::Error> {
    let Some(node) = top_nodes.peek() else {
        return Ok(None);
    };

    let NodeValue::List(list) = &node.data().value else {
        return Ok(None);
    };

    if list.list_type != ListType::Bullet {
        return Ok(None);
    }

    if !starts_with_metadata_entry(*node) {
        bail!("Leading bullet list must contain key-value metadata.");
    }

    let node = top_nodes
        .next()
        .expect("Peek above ensures that there is a node");

    extract_req_fields(node.children().peekable())
        .context("Failed to extract requirement fields from the bullet list")
        .map(Some)
}

#[derive(Default)]
struct ReqFields {
    parents: Option<Vec<RequirementRelation>>,
    children: Option<Vec<RequirementRelation>>,
    manual_verification: Option<bool>,
    deprecated: Option<bool>,
    exclude: Option<bool>,
    optional: Option<bool>,
    replaces: Option<Vec<ReqId>>,
    kind: Option<String>,
    draft: Option<bool>,
    properties: Option<Properties>,
}

#[derive(PartialEq, Eq)]
enum FieldKey {
    Parents,
    Children,
    ManualVerification,
    Deprecated,
    Exclude,
    Optional,
    Replaces,
    Properties,
    Kind,
    Draft,
}

impl FieldKey {
    fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "parents" => FieldKey::Parents,
            "children" => FieldKey::Children,
            "manual verification" | "manual" => FieldKey::ManualVerification,
            "deprecated" => FieldKey::Deprecated,
            "exclude" => FieldKey::Exclude,
            "optional" => FieldKey::Optional,
            "replaces" => FieldKey::Replaces,
            "kind" => FieldKey::Kind,
            "draft" => FieldKey::Draft,
            _ => FieldKey::Properties,
        }
    }
}

impl std::fmt::Display for FieldKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FieldKey::Parents => write!(f, "Parents"),
            FieldKey::Children => write!(f, "Children"),
            FieldKey::ManualVerification => write!(f, "Manual Verification"),
            FieldKey::Deprecated => write!(f, "Deprecated"),
            FieldKey::Exclude => write!(f, "Exclude"),
            FieldKey::Optional => write!(f, "Optional"),
            FieldKey::Replaces => write!(f, "Replaces"),
            FieldKey::Kind => write!(f, "Kind"),
            FieldKey::Draft => write!(f, "Draft"),
            FieldKey::Properties => write!(f, "Properties"),
        }
    }
}

fn extract_req_fields(
    mut children: std::iter::Peekable<
        comrak::arena_tree::Children<'_, std::cell::RefCell<comrak::nodes::Ast>>,
    >,
    source: &str,
    source_index: &SourceIndex,
) -> Result<ReqFields, anyhow::Error> {
    let mut fields = ReqFields::default();

    while let Some(node) = children.next()
        && let NodeValue::Item(list_item) = &node.data().value
        && list_item.list_type == ListType::Bullet
        && let Some(key_paragraph) = node.first_child()
        && matches!(key_paragraph.data().value, NodeValue::Paragraph)
        && let Some(first_child) = key_paragraph.first_child()
    {
        let mut para_children = key_paragraph.children();

        let (raw_key, raw_value) = if first_child.data().value == NodeValue::Strong
            && let Some(key_node) = first_child.first_child()
            && let NodeValue::Text(key_text) = &key_node.data().value
            && let Some((key, after_delim)) = key_text.split_once(':')
            && after_delim.is_empty()
        {
            let _ = para_children.next(); // skip key child

            let value = flattened_content(para_children, source, source_index);

            (key.to_string(), value)
        } else if matches!(first_child.data().value, NodeValue::Text(_)) {
            let kv = flattened_content(para_children, source, source_index);

            if let Some((key, value)) = kv.split_once(':') {
                (key.to_string(), value.to_string())
            } else {
                bail!(
                    "List key-value entry is missing the ':' delimiter at line '{}'",
                    first_child.data().sourcepos.start.line
                );
            }
        } else {
            bail!(
                "Keys in the requirement list must either be plain text or bold formatted and separated by ':' from the value"
            );
        };

        // comrak seems to escape '[]', so we need to unescape
        let raw_value = raw_value.trim().replace("\\[", "[").replace("\\]", "]");
        let field_key = FieldKey::from_str(&raw_key);

        match field_key {
            FieldKey::Parents | FieldKey::Children => {
                let relations: Vec<RequirementRelation> = json5::from_str(&raw_value)
                    .map_err(|err| anyhow!(err).context(format!("Property key: '{}'", raw_key)))?;

                if field_key == FieldKey::Parents {
                    if fields.parents.is_some() {
                        bail!("Duplicate entry! Key 'Parents' has been set more than once");
                    } else {
                        fields.parents = Some(relations);
                    }
                } else {
                    if fields.children.is_some() {
                        bail!("Duplicate entry! Key 'Children' has been set more than once");
                    } else {
                        fields.children = Some(relations);
                    }
                }
            }
            FieldKey::ManualVerification => {
                update_bool(&mut fields.manual_verification, &raw_value)
                    .context("Key: Manual Verification (or alias 'Manual')")?
            }
            FieldKey::Deprecated => {
                update_bool(&mut fields.deprecated, &raw_value).context("Key: Deprecated")?
            }
            FieldKey::Exclude => {
                update_bool(&mut fields.exclude, &raw_value).context("Key: Exclude")?
            }
            FieldKey::Optional => {
                update_bool(&mut fields.optional, &raw_value).context("Key: Optional")?
            }
            FieldKey::Replaces => {
                let req_ids: Vec<ReqId> = json5::from_str(&raw_value)?;

                if fields.replaces.is_some() {
                    bail!("Duplicate entry! Key 'Replaces' has been set more than once");
                } else {
                    fields.replaces = Some(req_ids);
                }
            }
            FieldKey::Kind => {
                let kind: String = json5::from_str(&raw_value)?;

                if fields.kind.is_some() {
                    bail!("Duplicate entry! Key 'Kind' has been set more than once");
                } else {
                    fields.kind = Some(kind);
                }
            }
            FieldKey::Draft => update_bool(&mut fields.draft, &raw_value).context("Key: Draft")?,
            FieldKey::Properties => {
                let value: serde_json::Value = json5::from_str(&raw_value)?;

                if let Some(properties) = &mut fields.properties {
                    properties.insert(raw_key.to_string(), value);
                } else {
                    let mut map = serde_json::Map::new();
                    map.insert(raw_key.to_string(), value);
                    fields.properties = Some(map);
                }
            }
        }
    }

    Ok(fields)
}

/// The original source text covered by the given inline nodes, from the start
/// of the first to the end of the last node.
fn flattened_content(
    children: comrak::arena_tree::Children<'_, std::cell::RefCell<comrak::nodes::Ast>>,
    source: &str,
    source_index: &SourceIndex,
) -> String {
    let nodes: Vec<_> = children.collect();
    source_index
        .slice_nodes(source, &nodes)
        .unwrap_or_default()
        .to_string()
}

fn match_bool(s: &str) -> Result<bool, anyhow::Error> {
    match s.trim().to_lowercase().as_str() {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => bail!("Expected either 'true' or 'false', but found '{}'", s),
    }
}

fn update_bool(b: &mut Option<bool>, new: &str) -> Result<(), anyhow::Error> {
    let new_b = match_bool(new)?;

    if b.is_some() {
        bail!("Duplicate entry! Key has been set more than once");
    } else {
        *b = Some(new_b);
    }

    Ok(())
}
