
create table ProductAnnotationSources (
    latest_collection integer not null references Collections (id) on delete cascade,
    product_id text not null,
    schema_hash text not null references Schemas (content_hash) on delete cascade,
    filepath text not null,
    primary key (product_id, schema_hash, filepath),
    foreign key (product_id, filepath) references ProductRelatedHashedFiles (product_id, filepath) on delete cascade
);

create table AddedAnnotationSources (
    product_id text not null,
    schema_hash text not null,
    filepath text not null,
    primary key (product_id, schema_hash, filepath),
    foreign key (product_id, schema_hash, filepath) references ProductAnnotationSources (product_id, schema_hash, filepath) on delete cascade
);

create trigger AnnotationSourceInsertions
after insert on ProductAnnotationSources
for each row
begin
    insert into AddedAnnotationSources (
        product_id,
        schema_hash,
        filepath
    )
    values (
        new.product_id,
        new.schema_hash,
        new.filepath
    );
end;

create table RemovedAnnotationSources (
    product_id text not null,
    schema_hash text not null,
    filepath text not null,
    primary key (product_id, schema_hash, filepath)
);

create trigger AnnotationSourceDeletions
after delete on ProductAnnotationSources
for each row
begin
    insert into RemovedAnnotationSources (
        product_id,
        schema_hash,
        filepath
    )
    values (
        old.product_id,
        old.schema_hash,
        old.filepath
    );
end;

create table SchemaTraceProperties (
    schema_hash text not null references Schemas (content_hash) on delete cascade,
    property_key text not null,
    value_hash text not null references GeneralJson (hash) on delete restrict,
    primary key (schema_hash, property_key)
);

create table AnnotationCollectConfigs (
    latest_collection integer not null references Collections (id) on delete cascade,
    product_id text not null,
    cfg_entry integer not null,
    path text not null,
    source_hash text not null references GeneralJson (hash) on delete restrict,
    origin_hash text references GeneralJson (hash) on delete restrict,
    pattern text,
    primary key (product_id, cfg_entry),
    foreign key (product_id, cfg_entry) references CollectConfigs (product_id, entry_number) on delete restrict
);

create table ConfigTraceProperties (
    latest_collection integer not null references Collections (id) on delete cascade,
    product_id text not null,
    cfg_entry integer not null,
    property_key text not null,
    value_hash text not null references GeneralJson (hash) on delete restrict,
    primary key (product_id, cfg_entry, property_key),
    foreign key (product_id, cfg_entry) references CollectConfigs (product_id, entry_number) on delete restrict
);

-- Table to store all traces.
-- [req("trace.origin", "changes.track")]
create table Traces (
    -- Used to detect duplicate trace entries in one collection for the same line
    latest_collection integer not null references Collections (id) on delete cascade,
    -- Hash of the file content.
    file_hash text not null references FileHashes (hash) on delete cascade,
    -- Line the trace was detected at in the file.
    line integer not null,
    -- Trace kind (0 = clarifies, 1 = satisfies, 2 = verifies, 3 = links).
    -- [req("trace.kind")]
    kind integer not null,
    primary key (file_hash, line)
);

-- Table to store custom properties of traces.
-- [req("trace.properties")]
create table TraceProperties (
    -- Used to detect duplicate property keys in one collection for the same trace
    latest_collection integer not null references Collections (id) on delete cascade,
    -- Hash of the file content.
    file_hash text not null,
    -- Line the trace was detected at.
    line integer not null,
    -- Custom property of the trace. e.g. "critical"
    property_key text not null,
    value_hash text not null references GeneralJson (hash) on delete restrict,
    primary key (file_hash, line, property_key),
    foreign key (file_hash, line) references Traces (file_hash, line) on delete cascade
);

-- Table to store requirement IDs linked to traces that were detected in the content mapping to the file hash.
-- Entries in this table had no product ID set.
--
-- **Note:** Actual mapping to the Requirements table is done in ProductRelatedFiles.
-- [req("trace.id", "trace.mult_reqs")]
create table DetectedReqTraces (
    -- Used to detect duplicate requirement entries in one collection for the same trace
    latest_collection integer not null references Collections (id) on delete cascade,
    -- Requirement ID that is directly set on the trace.
    req_id text not null,
    -- Hash of the file content.
    file_hash text not null,
    -- Line the trace was detected at.
    line integer not null,
    primary key (req_id, file_hash, line),
    foreign key (file_hash, line) references Traces (file_hash, line) on delete cascade
);

-- Table to store requirements traced by explicitly specifying the product ID.
--
-- **Note:** Actual mapping to the Requirements table is done in ProductRelatedFiles.
-- [req("trace.id", "trace.mult_reqs")]
create table DetectedProductReqTraces (
    -- Used to detect duplicate requirement entries in one collection for the same trace
    latest_collection integer not null references Collections (id) on delete cascade,
    -- Product ID set explicitly for the requirement trace.
    --
    -- **Note:** Not referencing the Products table, because the set product might not be collected.
    product_id text not null,
    -- Requirement ID that is directly set on the trace.
    req_id text not null,
    -- Hash of the file content.
    file_hash text not null,
    -- Line the trace was detected at.
    line integer not null,
    primary key (product_id, req_id, file_hash, line),
    foreign key (file_hash, line) references Traces (file_hash, line) on delete cascade
);

-- Table to store language elements such as functions, tests, structs, enums, classes, ...
--
-- Note: Elements are uniquely identifiable by filepath and line number.
-- Due to feature flags or language semantics, idents may be declared multiple times, and are therefore not unique.
-- [req("trace.element")]
create table Elements (
    -- Used to detect duplicate entries in one collection for the same element
    latest_collection integer not null references Collections (id) on delete cascade,
    -- Name of the element.
    --
    -- **Note:** The fully qualified identifier is stored in ElementIdents.
    name text not null,
    -- Hash of the file content.
    file_hash text not null references FileHashes (hash) on delete cascade,
    -- Line the element is defined at.
    definition_line integer not null,
    -- Line the element span starts.
    -- [req("trace.element.span")]
    start_line integer not null,
    -- Line the element span ends.
    -- [req("trace.element.span")]
    end_line integer not null,
    -- Type of the element.
    -- [req("trace.element.kind")]
    kind integer not null,
    -- Optional hash of the content of the element.
    --
    -- **Note:** Not stored in GeneralTexts, because the file content itself is,
    -- and this is primarily to identify moved elements.
    content_hash text,
    primary key (file_hash, definition_line),
    constraint start_le_end check (start_line <= end_line),
    constraint def_in_span check (start_line <= definition_line and definition_line <= end_line)
);

create table ElementIdents (
    latest_collection integer not null references Collections (id) on delete cascade,
    product_id text not null,
    -- File the element is defined in.
    filepath text not null,
    -- Hash of the file content.
    file_hash text not null,
    -- Line the element is defined at.
    definition_line integer not null,
    ident text not null,
    -- Source for the ident name
    -- e.g. directly in schema or language server index format
    source_hash text not null references GeneralJson (hash) on delete restrict,
    primary key (product_id, filepath, definition_line, source_hash),
    foreign key (product_id, filepath) references ProductRelatedHashedFiles (product_id, filepath) on delete cascade,
    foreign key (file_hash, definition_line) references Elements (file_hash, definition_line) on delete cascade
);

-- Table to store language code blocks that are linked to traces.
-- [req("trace.code_block")]
create table TracedCodeBlocks (
    -- Used to detect duplicate code block entries in one collection
    latest_collection integer not null references Collections (id) on delete cascade,
    -- Hash of the file content.
    file_hash text not null,
    -- Line the trace related to the code block is set.
    traced_line integer not null,
    -- Line the code block span starts.
    -- [req("trace.code_block.span")]
    start_line integer not null,
    -- Line the code block span ends.
    -- [req("trace.code_block.span")]
    end_line integer not null,
    -- The code block kind. other=0, if=1, else-if=2, else=3, loop=4, while=5, for=6, match/case=7,
    kind integer not null,
    -- Optional hash of the code block.
    --
    -- **Note:** Not stored in GeneralTexts, because the file content itself is,
    -- and this is primarily to identify moved code blocks.
    content_hash text,
    primary key (file_hash, traced_line),
    foreign key (file_hash, traced_line) references Traces (file_hash, line) on delete cascade,
    constraint start_le_trace_le_end check (start_line <= traced_line and traced_line <= end_line)
);

-- Table to store direct links between elements and traces.
--
-- ```rust
-- #[derive(Debug)]         ... <- element start line
-- #[req("trace.element")]  ... <- traced line
-- fn foo() {               ... <- definition line
--   //...
-- }                        ... <- end line
-- ```
--
-- [req("trace.element")]
create table DirectTracedElements (
    -- Used to detect duplicate traced element entries in one collection
    latest_collection integer not null references Collections (id) on delete cascade,
    -- Hash of the file content.
    file_hash text not null,
    -- Line the trace related to the element was detected at.
    traced_line integer not null,
    -- Line the element is defined at.
    element_definition_line integer not null,
    primary key (
        file_hash,
        traced_line,
        element_definition_line
    ),
    foreign key (file_hash, element_definition_line) references Elements (file_hash, definition_line) on delete cascade,
    foreign key (file_hash, traced_line) references Traces (file_hash, line) on delete cascade
);

-- Table to store line spans that must be excluded from code coverage analysis.
--
-- TODO: add req trace
create table CoverageBlockExcludes (
    -- Used to detect duplicate entries in one collection
    latest_collection integer not null references Collections (id) on delete cascade,
    -- Hash of the file content.
    file_hash text not null references FileHashes (hash) on delete cascade,
    -- First line that must be excluded from code coverage analysis until the `end_line`.
    start_line integer not null,
    -- Last line that must be excluded (inclusive) from code coverage analysis.
    end_line integer not null,
    -- Hash of the rationale explaining why the spanned lines must be excluded from code coverage calculations.
    rationale_hash text not null references GeneralTexts (hash) on delete restrict,
    primary key (file_hash, start_line),
    constraint start_le_end check (start_line <= end_line)
);

-- Table to store lines that must be excluded from code coverage analysis.
--
-- TODO: add req trace
create table CoverageLineExcludes (
    -- Used to detect duplicate entries in one collection
    latest_collection integer not null references Collections (id) on delete cascade,
    -- Hash of the file content.
    file_hash text not null references FileHashes (hash) on delete cascade,
    -- Line that must be excluded from code coverage analysis.
    line integer not null,
    -- Hash of the rationale explaining why the line must be excluded from code coverage analysis.
    rationale_hash text not null references GeneralTexts (hash) on delete restrict,
    primary key (file_hash, line)
);

create view ExcludedLineRanges as
select
    pf.latest_collection,
    pf.product_id,
    pf.filepath,
    pf.file_hash,
    cbe.start_line,
    cbe.end_line
from CoverageBlockExcludes cbe, ProductRelatedFiles pf
where cbe.latest_collection = pf.latest_collection
and cbe.file_hash = pf.file_hash

union

select
    pf.latest_collection,
    pf.product_id,
    pf.filepath,
    pf.file_hash,
    cle.line as start_line,
    cle.line as end_line
from CoverageLineExcludes cle, ProductRelatedFiles pf
where cle.latest_collection = pf.latest_collection
and cle.file_hash = pf.file_hash;
