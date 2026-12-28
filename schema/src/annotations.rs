use crate::media_type::MediaType;
use crate::path::RelativePathBuf;

use crate::product::ProductId;
use crate::requirements::RequirementPk;
use crate::{ContentSpan, ConversionError, FmtHash, Origin, Properties};

/// Defines the schema to exchange mantra annotation related information.
/// [req("exchange.traces.schema")]
#[derive(
    Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct AnnotationSchema {
    /// The schema version.
    /// [req("exchange.versioned")]
    #[serde(serialize_with = "crate::serialize_schema_version")]
    pub schema_version: Option<String>,
    /// Optional product ID to specify the product the annotations are part of.
    /// If this field is not set, the ID of the product whose configuration included this schema is used.
    pub product_id: Option<ProductId>,
    /// List of files that contain mantra annotations.
    pub files: Vec<FileAnnotations>,
    /// Optional properties related to detected anchors in all files in this entry.
    pub anchor_properties: Option<Properties>,
    /// Optional base origin of the files in this entry.
    /// e.g. specific branch or commit from a git repository
    pub origin: Option<Origin>,
    /// Optional MIME/Media type of the general text added with this schema.
    /// e.g exclusion rationale
    ///
    /// **Note:** This has no affect on the MIME/Media types of the file content.
    /// This is extracted based on the file extension.
    pub media_type: Option<MediaType>,
}

impl crate::Schema for AnnotationSchema {
    fn version(&self) -> &str {
        if let Some(version) = &self.schema_version {
            version
        } else {
            crate::SCHEMA_VERSION
        }
    }

    fn product_id(&self) -> &Option<ProductId> {
        &self.product_id
    }

    fn origin(&self) -> &Option<Origin> {
        &self.origin
    }

    fn media_type(&self) -> &Option<MediaType> {
        &self.media_type
    }
}

/// The annotation information per file.
/// [req("changes.track.traces.files")]
#[derive(
    Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct FileAnnotations {
    /// File that contains traces and/or elements.
    /// [req("trace.origin")]
    #[schemars(with = "String")]
    pub filepath: RelativePathBuf,
    /// Hash of the file content to detect changes.
    pub file_hash: FmtHash,
    /// Annotations found in the file.
    pub annotations: Annotations,
    /// Content of the file.
    pub content: Option<String>,
}

/// The annotation information mantra can collect.
#[derive(
    Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct Annotations {
    /// Anchors detected in the file.
    #[serde(default)]
    pub anchors: Vec<Anchor>,
    /// Relevant regions detected in the file.
    /// e.g. an item or code block a trace is linked to.
    #[serde(default)]
    pub regions: Vec<Region>,
}

/// A *mantra* anchor is either a trace or coverage exclusion.
#[derive(
    Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct Anchor {
    /// The anchor kind eg. trace or coverage exclusion.
    pub kind: AnchorKind,
    /// The span of the anchor marker.
    pub span: ContentSpan,
    /// Optional related region that is linked to the anchor.
    pub related_region_span: Option<ContentSpan>,
    /// List of custom properties that may be set on an anchor.
    pub properties: Option<Properties>,
}

impl std::fmt::Display for Anchor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} at '{}'", self.kind, self.span)?;

        if let Some(block_span) = &self.related_region_span {
            write!(f, ". Related block spanning '{}'", block_span)?
        }

        Ok(())
    }
}

#[derive(
    Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum AnchorKind {
    Trace(Trace),
    CoverageExclusion(CoverageExclusion),
}

impl std::fmt::Display for AnchorKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AnchorKind::Trace(trace) => write!(f, "{}", trace),
            AnchorKind::CoverageExclusion(coverage_exclusion) => {
                write!(f, "{}", coverage_exclusion)
            }
        }
    }
}

/// Coverage exclusion information found in a file.
/// e.g. markers in code files may be used to exclude uncoverable lines from being considered for code coverage metrics.
///
/// TODO: add requirement trace
#[derive(
    Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize, schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
pub struct CoverageExclusion {
    /// Mandatory rationale on why the exclusion is acceptable.
    pub rationale: String,
}

impl std::fmt::Display for CoverageExclusion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Coverage exclusion")
    }
}

/// A *mantra* trace.
/// [req("trace")]
#[derive(
    Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct Trace {
    /// The requirement IDs that are referenced by the trace.
    /// May optionally set the product ID in addition to the requirement ID.
    ///
    /// e.g. `"req-id"` or `{ id: "req-id", product_id: "product-id" }`
    ///
    /// [req("trace.id", "trace.mult_reqs")]
    pub ids: Vec<RequirementPk>,
    /// Trace kind.
    /// [req("trace.kind`")]
    pub kind: TraceKind,
}

impl std::fmt::Display for Trace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Traces '{}'",
            self.ids
                .iter()
                .map(|r| r.id.to_string())
                .collect::<Vec<String>>()
                .join("', '")
        )?;

        Ok(())
    }
}

/// The trace kind.
/// [req("trace.kind")]
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum TraceKind {
    /// Trace links to an artifact that provides clarification for a requirement.
    Clarifies = 0,
    /// Trace links to an artifact that satisfies a requirement.
    Satisfies = 1,
    /// Trace links to an artifact that verifies a requirement.
    Verifies = 2,
    /// Trace link that provides no additional information.
    Links = 3,
}

impl TraceKind {
    pub fn as_number(&self) -> i32 {
        *self as i32
    }
}

impl TryFrom<i64> for TraceKind {
    type Error = ConversionError;

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(TraceKind::Clarifies),
            1 => Ok(TraceKind::Satisfies),
            2 => Ok(TraceKind::Verifies),
            3 => Ok(TraceKind::Links),
            _ => Err(ConversionError::UnknownKind),
        }
    }
}

/// A generic region that may be linked to an anchor or is a standalone named item.
#[derive(
    Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct Region {
    /// The kind of the region.
    pub kind: RegionKind,
    /// The span of the region.
    pub span: ContentSpan,
    /// The SHA256 hash of the region's content.
    pub content_hash: Option<FmtHash>,
}

#[derive(
    Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum RegionKind {
    Named(Item),
    Unnamed(UnnamedRegionKind),
}

/// The kind of a region that has no name that could identify it.
/// e.g. if, for, while, ...
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum UnnamedRegionKind {
    /// Fallback for unnamed regions that do not fit with any other variant.
    Other = 0,
    /// A selection construct.
    /// e.g. if, else, match, switch, ...
    #[serde(
        alias = "if",
        alias = "elsif",
        alias = "else",
        alias = "match",
        alias = "switch",
        alias = "case"
    )]
    Selection = 1,
    /// A loop construct.
    /// e.g. while, for, loop, ...
    #[serde(alias = "while", alias = "do_while", alias = "for")]
    Loop = 2,
    /// A variable.
    ///
    /// It is unnamed, because a variable declaration may create multiple names,
    /// and names can be shadowed.
    Variable = 3,
    #[serde(alias = "method_call")]
    FunctionCall = 4,
    MacroInvocation = 5,
    #[serde(alias = "trait_implementation", alias = "interface_implementation")]
    /// An implementation for a type.
    /// eg. `impl` block in Rust.
    Implementation = 6,
    /// An anonymous block.
    /// eg. closure, code block, ...
    #[serde(alias = "closure", alias = "block")]
    AnonymousBlock = 7,
    #[serde(alias = "use", alias = "extern")]
    Import = 8,
}

impl UnnamedRegionKind {
    pub fn as_number(&self) -> i32 {
        *self as i32
    }
}

impl TryFrom<i64> for UnnamedRegionKind {
    type Error = ConversionError;

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            _ if value == UnnamedRegionKind::Other.as_number() as i64 => {
                Ok(UnnamedRegionKind::Other)
            }
            _ if value == UnnamedRegionKind::Selection.as_number() as i64 => {
                Ok(UnnamedRegionKind::Selection)
            }
            _ if value == UnnamedRegionKind::Loop.as_number() as i64 => Ok(UnnamedRegionKind::Loop),
            _ if value == UnnamedRegionKind::Variable.as_number() as i64 => {
                Ok(UnnamedRegionKind::Variable)
            }
            _ if value == UnnamedRegionKind::FunctionCall.as_number() as i64 => {
                Ok(UnnamedRegionKind::FunctionCall)
            }
            _ if value == UnnamedRegionKind::MacroInvocation.as_number() as i64 => {
                Ok(UnnamedRegionKind::MacroInvocation)
            }
            _ if value == UnnamedRegionKind::Implementation.as_number() as i64 => {
                Ok(UnnamedRegionKind::Implementation)
            }
            _ if value == UnnamedRegionKind::AnonymousBlock.as_number() as i64 => {
                Ok(UnnamedRegionKind::AnonymousBlock)
            }
            _ if value == UnnamedRegionKind::Import.as_number() as i64 => {
                Ok(UnnamedRegionKind::Import)
            }
            _ => Err(ConversionError::UnknownKind),
        }
    }
}

/// An item representing a named region.
/// e.g. function, module, type, ...
#[derive(
    Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct Item {
    /// The fully qualified identifiers of the item.
    ///
    /// **Note:**
    pub idents: Option<Vec<ItemIdentifier>>,
    /// The item name.
    ///
    /// **Note:** This is not the fully qualified identifier.
    pub name: String,
    /// The kind of the item.
    pub kind: ItemKind,
}

impl std::fmt::Display for Item {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.kind == ItemKind::Test {
            write!(f, "test: ")?;
        }

        write!(f, "{}", self.name)
    }
}

/// Defines supported item kinds.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum ItemKind {
    /// Variant that should be used if no other one fits.
    Other = 0,
    /// Marks an element as a test or test case.
    #[serde(alias = "test_case")]
    Test = 1,
    /// A module or package.
    #[serde(alias = "mod", alias = "package")]
    Module = 2,
    /// A function or method.
    #[serde(alias = "fn", alias = "method")]
    Function = 3,
    /// A static.
    Static = 4,
    /// A constant.
    Const = 5,
    /// A type, struct, enum, class, or union.
    #[serde(alias = "struct", alias = "enum", alias = "class", alias = "union")]
    Type = 6,
    /// A field or property.
    #[serde(alias = "property")]
    Field = 7,
    /// A trait, interface, or other abstract type.
    #[serde(alias = "interface", alias = "abstract_type")]
    Trait = 8,
    /// A function signature or virtual function that has no *body*.
    /// It is likely declared inside a trait/interface.
    #[serde(alias = "virtual_function")]
    FunctionSignature = 9,
    /// A macro.
    Macro = 10,
}

impl ItemKind {
    pub fn as_number(&self) -> i32 {
        *self as i32
    }
}

impl TryFrom<i64> for ItemKind {
    type Error = ConversionError;

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(ItemKind::Other),
            1 => Ok(ItemKind::Test),
            2 => Ok(ItemKind::Module),
            3 => Ok(ItemKind::Function),
            4 => Ok(ItemKind::Static),
            5 => Ok(ItemKind::Const),
            6 => Ok(ItemKind::Type),
            7 => Ok(ItemKind::Field),
            8 => Ok(ItemKind::Trait),
            9 => Ok(ItemKind::FunctionSignature),
            10 => Ok(ItemKind::Macro),
            _ => Err(ConversionError::UnknownKind),
        }
    }
}

/// A fully qualified identifier.
#[derive(
    Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize, schemars::JsonSchema,
)]
pub struct ItemIdentifier {
    /// Identifier name.
    pub value: String,
    /// The hash of the product configuration resulting in this identifier for an item.
    /// eg. feature flags or target settings
    pub config: FmtHash,
}
