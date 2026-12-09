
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

create table SchemaAnchorProperties (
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

create table ConfigAnchorProperties (
    latest_collection integer not null references Collections (id) on delete cascade,
    product_id text not null,
    cfg_entry integer not null,
    property_key text not null,
    value_hash text not null references GeneralJson (hash) on delete restrict,
    primary key (product_id, cfg_entry, property_key),
    foreign key (product_id, cfg_entry) references CollectConfigs (product_id, entry_number) on delete restrict
);

create table ContentSpans (
    -- Used to detect duplicate span entries in one collection for the same start position.
    latest_collection integer not null references Collections (id) on delete cascade,
    -- Hash of the file content.
    file_hash text not null references FileHashes (hash) on delete cascade,
    -- Start line of the content span in the file.
    start_line integer not null,
    -- Start column of the content span in the file.
    start_column integer not null,
    -- Optional end line of the content span in the file.
    --
    -- **Note:** `null` means that this content span only spans one line.
    end_line integer,
    -- Optional end column of the content span in the file.
    --
    -- **Note:** `null` means that this content span goes till the end of the `end_line`.
    end_column integer,
    primary key (file_hash, start_line, start_column),
    constraint line_start_le_end check (end_line is null or start_line <= end_line),
    constraint column_start_le_end check (
        end_column is null
        or (end_line is not null and start_line != end_line)
        or start_column <= end_column
    )
);

create table Anchors (
    latest_collection integer not null references Collections (id) on delete cascade,
    file_hash text not null,
    start_line integer not null,
    start_column integer not null,
    related_region_start_line integer,
    related_region_start_column integer,
    primary key (file_hash, start_line, start_column),
    foreign key (file_hash, start_line, start_column) references ContentSpans (file_hash, start_line, start_column) on delete cascade,
    foreign key (file_hash, related_region_start_line, related_region_start_column) references ContentSpans (file_hash, start_line, start_column)
);

create table AnchorProperties (
    latest_collection integer not null references Collections (id) on delete cascade,
    file_hash text not null,
    start_line integer not null,
    start_column integer not null,
    -- Custom property of the anchor. e.g. "critical"
    property_key text not null,
    value_hash text not null references GeneralJson (hash) on delete restrict,
    primary key (file_hash, start_line, start_column, property_key),
    foreign key (file_hash, start_line, start_column) references Anchors (file_hash, start_line, start_column) on delete cascade
);

-- Table to store all traces.
-- [req("trace.origin", "changes.track")]
create table Traces (
    -- Used to detect duplicate trace entries in one collection for the same line
    latest_collection integer not null references Collections (id) on delete cascade,
    file_hash text not null,
    -- Start line the trace was detected at in the file.
    start_line integer not null,
    -- Start column the trace was detected at in the file.
    start_column integer not null,
    -- Trace kind (0 = clarifies, 1 = satisfies, 2 = verifies, 3 = links).
    -- [req("trace.kind")]
    kind integer not null,
    primary key (file_hash, start_line, start_column),
    foreign key (file_hash, start_line, start_column) references Anchors (file_hash, start_line, start_column) on delete cascade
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
    start_line integer not null,
    start_column integer not null,
    primary key (req_id, file_hash, start_line, start_column),
    foreign key (file_hash, start_line, start_column) references Traces (file_hash, start_line, start_column) on delete cascade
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
    start_line integer not null,
    start_column integer not null,
    primary key (product_id, req_id, file_hash, start_line, start_column),
    foreign key (file_hash, start_line, start_column) references Traces (file_hash, start_line, start_column) on delete cascade
);

create table Regions (
    -- Used to detect duplicate entries in one collection for the same region
    latest_collection integer not null references Collections (id) on delete cascade,
    -- Hash of the file content.
    file_hash text not null,
    start_line integer not null,
    start_column integer not null,
    -- Optional hash of the content of the region.
    --
    -- **Note:** Not stored in GeneralTexts, because the file content itself is,
    -- and this is primarily to identify moved regions.
    content_hash text,
    primary key (file_hash, start_line, start_column),
    foreign key (file_hash, start_line, start_column) references ContentSpans (file_hash, start_line, start_column) on delete cascade
);

-- Table to store items (named regions).
create table Items (
    -- Used to detect duplicate entries in one collection for the same item
    latest_collection integer not null references Collections (id) on delete cascade,
    -- Hash of the file content.
    file_hash text not null,
    start_line integer not null,
    start_column integer not null,
    -- Name of the item.
    --
    -- **Note:** The fully qualified identifier is stored in ItemIdents.
    name text not null,
    -- The kind of the item such as functions, tests, structs, enums, classes, ...
    kind integer not null,
    primary key (file_hash, start_line, start_column),
    foreign key (file_hash, start_line, start_column) references Regions (file_hash, start_line, start_column) on delete cascade
);

create table ItemIdents (
    latest_collection integer not null references Collections (id) on delete cascade,
    product_id text not null,
    -- The product configuration the ident is valid in
    config_hash text not null references GeneralJson (hash) on delete restrict,
    -- File the element is defined in.
    filepath text not null,
    -- Hash of the file content.
    file_hash text not null,
    start_line integer not null,
    start_column integer not null,
    ident text not null,
    primary key (product_id, filepath, start_line, start_column, config_hash),
    foreign key (product_id, filepath) references ProductRelatedHashedFiles (product_id, filepath) on delete cascade,
    foreign key (file_hash, start_line, start_column) references Items (file_hash, start_line, start_column) on delete cascade
);

create table UnnamedRegions (
    latest_collection integer not null references Collections (id) on delete cascade,
    -- Hash of the file content.
    file_hash text not null,
    start_line integer not null,
    start_column integer not null,
    -- The kind of the unnamed region such as selections, loops, anonymous blocks, ...
    kind integer not null,
    primary key (file_hash, start_line, start_column),
    foreign key (file_hash, start_line, start_column) references Regions (file_hash, start_line, start_column) on delete cascade
);

-- Table to store coverage exclusions.
-- Regions mapped to such exclusion anchors must be excluded from coverage analysis.
create table CoverageExclusions (
    -- Used to detect duplicate entries in one collection
    latest_collection integer not null references Collections (id) on delete cascade,
    -- Hash of the file content.
    file_hash text not null,
    start_line integer not null,
    start_column integer not null,
    -- Hash of the rationale explaining why the related region must be excluded from code coverage analysis.
    rationale_hash text not null references GeneralTexts (hash) on delete restrict,
    primary key (file_hash, start_line, start_column),
    foreign key (file_hash, start_line, start_column) references Anchors (file_hash, start_line, start_column) on delete cascade
);

-- Table to store relations between anchors and regions.
--
-- ```rust
-- #[derive(Debug)]         ... <- item start
-- #[req("trace.element")]  ... <- anchor is the req-macro, mapping the trace to the item region
-- fn foo() {               ...
--   //...
-- }                        ... <- item end
-- ```
create table AnchorRelatedRegions (
    latest_collection integer not null references Collections (id) on delete cascade,
    -- Hash of the file content.
    file_hash text not null,
    anchor_start_line integer not null,
    anchor_start_column integer not null,
    region_start_line integer not null,
    region_start_column integer not null,
    primary key (
        file_hash,
        anchor_start_line,
        anchor_start_column,
        region_start_line,
        region_start_column
    ),
    foreign key (file_hash, anchor_start_line, anchor_start_column) references Anchors (file_hash, start_line, start_column) on delete cascade,
    foreign key (file_hash, region_start_line, region_start_column) references Regions (file_hash, start_line, start_column) on delete cascade
);
