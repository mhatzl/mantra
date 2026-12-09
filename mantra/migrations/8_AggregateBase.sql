-- Table to map requirement traces to products.
--
-- **Note:** Requirement trace could either be in DetectedReqTraces or DetectedProductReqTraces,
-- because requirement traces without an explicit product ID are mapped to any product that
-- collects content the trace is located in.
-- [req("trace.id", "trace.mult_reqs")]
create table DirectProductReqTraces (
    product_id text not null,
    req_id text not null,
    filepath text not null,
    file_hash text not null,
    start_line integer not null,
    start_column integer not null,
    primary key (product_id, req_id, filepath, start_line, start_column),
    foreign key (file_hash, start_line, start_column) references Traces (file_hash, start_line, start_column) on delete cascade,
    foreign key (product_id, req_id) references Requirements (product_id, id) on delete cascade,
    foreign key (product_id, filepath)
        references ProductRelatedHashedFiles (product_id, filepath) on delete cascade
);

-- Table to represent the requirement hierarchy.
--
-- [req("req.hierarchy")]
create table RequirementHierarchies (
    -- Product ID the child requirement is defined in.
    child_product_id text not null,
    -- The ID of the child requirement, whose content referenced the parent ID.
    child_req_id text not null,
    -- The product ID the parent requirement is defined in.
    parent_product_id text not null,
    -- The ID of the parent requirement.
    parent_req_id text not null,
    -- 'true' makes the child requirement optional for the parent requirement.
    optional bool not null,
    primary key (child_product_id, child_req_id, parent_product_id, parent_req_id),
    foreign key (child_product_id, child_req_id) references Requirements (product_id, id) on delete cascade,
    foreign key (parent_product_id, parent_req_id) references Requirements (product_id, id) on delete cascade
);

-- Contains tables used as base for many follow up analysis steps.

-- Contains requirements that have no parents.
-- Root requirements also have no parents across products.
create table RootRequirements (
    product_id text not null,
    req_id text not null,
    primary key (product_id, req_id),
    foreign key (product_id, req_id) references Requirements(product_id, id) on delete cascade
);

-- Contains descendants per requirements.
create table RequirementDescendants (
    product_id text not null,
    req_id text not null,
    descendant_product_id text not null,
    descendant_req_id text not null,
    optional bool not null,
    primary key (product_id, req_id, descendant_product_id, descendant_req_id),
    foreign key (product_id, req_id) references Requirements(product_id, id) on delete cascade,
    foreign key (descendant_product_id, descendant_req_id) references Requirements(product_id, id) on delete cascade
);

-- Contains requirements that have no child requirements.
create table LeafRequirements (
    product_id text not null,
    req_id text not null,
    primary key (product_id, req_id),
    foreign key (product_id, req_id) references Requirements(product_id, id) on delete cascade
);

-- Contains requirements that are marked as `deprecated`.
--
-- **Note:** Propagates to child requirements if all parents are marked `exclude`.
create table DeprecatedRequirements (
    product_id text not null,
    req_id text not null,
    primary key (product_id, req_id),
    foreign key (product_id, req_id) references Requirements(product_id, id) on delete cascade
);

-- Contains requirements that are marked to `exclude` them.
--
-- **Note:** Propagates to child requirements if all parents are marked `exclude`.
create table ExcludedRequirements (
    product_id text not null,
    req_id text not null,
    primary key (product_id, req_id),
    foreign key (product_id, req_id) references Requirements(product_id, id) on delete cascade
);

-- Contains requirements that are marked as `draft`.
--
-- **Note:** Propagates to child requirements if all parents are marked `draft`.
create table DraftRequirements (
    product_id text not null,
    req_id text not null,
    primary key (product_id, req_id),
    foreign key (product_id, req_id) references Requirements(product_id, id) on delete cascade
);

-- Contains requirements that are marked as `optional`.
--
-- **Note:** Propagates to child requirements if all parents are marked `optional`.
create table OptionalRequirements (
    product_id text not null,
    req_id text not null,
    primary key (product_id, req_id),
    foreign key (product_id, req_id) references Requirements(product_id, id) on delete cascade
);

-- Contains requirements that are marked to require `manual verification`.
--
-- **Note:** Propagates to child requirements if all parents are marked to require `manual verification`.
create table ManualRequirements (
    product_id text not null,
    req_id text not null,
    primary key (product_id, req_id),
    foreign key (product_id, req_id) references Requirements(product_id, id) on delete cascade
);

-- Contains requirements that are neither deprecated nor excluded.
create table UsableRequirements (
    product_id text not null,
    req_id text not null,
    primary key (product_id, req_id),
    foreign key (product_id, req_id) references Requirements(product_id, id) on delete cascade
);

-- Contains *usable* requirements that are not part of the ManualRequirements table.
create table UsableNonManualRequirements (
    product_id text not null,
    req_id text not null,
    primary key (product_id, req_id),
    foreign key (product_id, req_id) references Requirements(product_id, id) on delete cascade
);

-- Contains *usable* requirements that are part of the ManualRequirements table.
create table UsableManualRequirements (
    product_id text not null,
    req_id text not null,
    primary key (product_id, req_id),
    foreign key (product_id, req_id) references Requirements(product_id, id) on delete cascade
);

-- Contains requirements that are satisfied either by a *satisfies* trace mentioning the ID,
-- or it is verified by a review if the requirement is part of the ManualRequirements table.
create table DirectlySatisfiedRequirements (
    product_id text not null,
    req_id text not null,
    primary key (product_id, req_id),
    foreign key (product_id, req_id) references Requirements(product_id, id) on delete cascade
);

-- Contains the regions affected by a trace.
create table TracedRegions (
    file_hash text not null,
    anchor_start_line integer not null,
    anchor_start_column integer not null,
    anchor_end_line integer,
    anchor_end_column integer,
    region_start_line integer not null,
    region_start_column integer not null,
    region_end_line integer,
    region_end_column integer,
    primary key (file_hash, anchor_start_line, anchor_start_column, region_start_line, region_start_column),
    foreign key (file_hash, anchor_start_line, anchor_start_column) references Traces (file_hash, start_line, start_column) on delete cascade,
    foreign key (file_hash, region_start_line, region_start_column) references Regions (file_hash, start_line, start_column) on delete cascade
);

-- Contains regions that must be excluded from coverage analysis.
create table ExcludedCoverageRegions (
    file_hash text not null references FileHashes (hash) on delete restrict,
    anchor_start_line integer not null,
    anchor_start_column integer not null,
    anchor_end_line integer,
    anchor_end_column integer,
    region_start_line integer not null,
    region_start_column integer not null,
    region_end_line integer,
    region_end_column integer,
    primary key (file_hash, anchor_start_line, anchor_start_column, region_start_line, region_start_column),
    foreign key (file_hash, anchor_start_line, anchor_start_column) references CoverageExclusions (file_hash, start_line, start_column) on delete cascade,
    foreign key (file_hash, region_start_line, region_start_column) references Regions (file_hash, start_line, start_column) on delete cascade
);

create table CollectedFileHashes (
    filepath text not null primary key references CollectedFiles(filepath) on delete cascade,
    file_hash text not null references FileHashes (hash) on delete restrict
);

-- Contains reviews that are obsolete and must **not** be used for further analysis.
create table ObsoleteReviews (
    product_id text not null,
    review_name text not null,
    primary key (product_id, review_name),
    foreign key (product_id, review_name) references Reviews(product_id, name) on delete cascade
);

create table ValidReviews (
    product_id text not null,
    review_name text not null,
    primary key (product_id, review_name),
    foreign key (product_id, review_name) references Reviews(product_id, name) on delete cascade
);

create view ReviewStates as
select
    product_id,
    review_name,
    0 as state
from ObsoleteReviews
union all
select
    product_id,
    review_name,
    1 as state
from ValidReviews;

-- Contains test runs that are obsolete and must **not** be used for further analysis.
create table ObsoleteTestRuns (
    product_id text not null,
    test_run_name text not null,
    primary key (product_id, test_run_name),
    foreign key (product_id, test_run_name) references TestRuns(product_id, name) on delete cascade
);

create table ValidTestRuns (
    product_id text not null,
    test_run_name text not null,
    primary key (product_id, test_run_name),
    foreign key (product_id, test_run_name) references TestRuns(product_id, name) on delete cascade
);

-- Contains the resolved state of test cases considering potential overrides from reviews.
create table ResolvedTestCaseStates (
    product_id text not null,
    test_run_name text not null,
    test_case_name text not null,
    -- State of the test case.
    -- 0=failed; 1=passed; 2=skipped; 3=unknown/running/not executed; 4=obsolete
    -- [req("testcov.test_case.state")]
    state integer not null,
    primary key (product_id, test_run_name, test_case_name),
    foreign key (product_id, test_run_name, test_case_name)
        references TestCases (product_id, test_run_name, name) on delete cascade
);

create view PassedTestCases as
select
    product_id,
    test_run_name,
    test_case_name
from ResolvedTestCaseStates
where state = 1;

create view SkippedTestCases as
select
    product_id,
    test_run_name,
    test_case_name
from ResolvedTestCaseStates
where state = 2;

create view FailedTestCases as
select
    product_id,
    test_run_name,
    test_case_name
from ResolvedTestCaseStates
-- Note: `unknown` is also considered as failure
where state != 1 and state != 2;

-- Contains test cases that passed and are **not** part of an obsolete test run.
create table UsableTestCases (
    product_id text not null,
    test_run_name text not null,
    test_case_name text not null,
    primary key (product_id, test_run_name, test_case_name),
    foreign key (product_id, test_run_name, test_case_name)
        references TestCases (product_id, test_run_name, name) on delete cascade
);

create table TestRunDescendants (
    product_id text not null,
    test_run_name text not null,
    descendant_test_run_name text not null,
    primary key (product_id, test_run_name, descendant_test_run_name),
    foreign key (product_id, test_run_name) references TestRuns(product_id, name) on delete cascade,
    foreign key (product_id, descendant_test_run_name) references TestRuns(product_id, name) on delete cascade
);

create table LeafTestRuns (
    product_id text not null,
    test_run_name text not null,
    primary key (product_id, test_run_name),
    foreign key (product_id, test_run_name) references TestRuns(product_id, name) on delete cascade
);

create table PassedTestRuns (
    product_id text not null,
    test_run_name text not null,
    primary key (product_id, test_run_name),
    foreign key (product_id, test_run_name) references TestRuns(product_id, name) on delete cascade
);

create table FailedTestRuns (
    product_id text not null,
    test_run_name text not null,
    primary key (product_id, test_run_name),
    foreign key (product_id, test_run_name) references TestRuns(product_id, name) on delete cascade
);

create table SkippedTestRuns (
    product_id text not null,
    test_run_name text not null,
    primary key (product_id, test_run_name),
    foreign key (product_id, test_run_name) references TestRuns(product_id, name) on delete cascade
);

-- Contains test tuns that are **not** obsolete and passed.
create table UsableTestRuns (
    product_id text not null,
    test_run_name text not null,
    primary key (product_id, test_run_name),
    foreign key (product_id, test_run_name) references TestRuns(product_id, name) on delete cascade
);

create view TestRunStates as
with BaseTestRunStates (
    product_id,
    test_run_name,
    state
) as (
    select
        product_id,
        test_run_name,
        0 as state
    from FailedTestRuns
    union all
    select
        product_id,
        test_run_name,
        1 as state
    from UsableTestRuns -- excludes obsolete test runs
    union all
    select
        product_id,
        test_run_name,
        2 as state
    from SkippedTestRuns
)
select
    product_id,
    test_run_name,
    state
from BaseTestRunStates
union all
-- to not overwrite failed or skipped obsolete test runs
select
    product_id,
    test_run_name,
    4 as state
from ObsoleteTestRuns ot
where not exists (
    select * from BaseTestRunStates bt
    where ot.product_id = bt.product_id
    and ot.test_run_name = bt.test_run_name
);

-- Contains line coverage from test runs with optional review overrides applied.
create table ResolvedTestRunLineCoverage (
    product_id text not null,
    test_run_name text not null,
    cov_filepath text not null,
    cov_file_hash text,
    cov_line integer not null,
    cov_state integer not null,
    primary key (
        product_id,
        test_run_name,
        cov_filepath,
        cov_line
    ),
    foreign key (
        product_id,
        test_run_name,
        cov_filepath,
        cov_line
    ) references TestRunLineCoverage (
        product_id,
        test_run_name,
        cov_filepath,
        cov_line
    ) on delete cascade
);

-- Contains line coverage from test cases with optional review overrides applied.
create table ResolvedTestCaseLineCoverage (
    product_id text not null,
    test_run_name text not null,
    test_case_name text not null,
    cov_filepath text not null,
    cov_file_hash text,
    cov_line integer not null,
    cov_state integer not null,
    primary key (
        product_id,
        test_run_name,
        test_case_name,
        cov_filepath,
        cov_line
    ),
    foreign key (
        product_id,
        test_run_name,
        test_case_name,
        cov_filepath,
        cov_line
    ) references TestCaseLineCoverage (
        product_id,
        test_run_name,
        test_case_name,
        cov_filepath,
        cov_line
    ) on delete cascade
);

create table ResolvedLineCoverageStates (
    latest_collection integer not null references Collections (id) on delete cascade,
    product_id text not null,
    cov_filepath text not null,
    cov_file_hash text,
    cov_line integer not null,
    cov_state integer not null,
    primary key (
        product_id,
        cov_filepath,
        cov_line
    )
);

create table AddedLineCoverage (
    product_id text not null,
    cov_filepath text not null,
    cov_file_hash text,
    cov_line integer not null,
    cov_state integer not null,
    primary key (
        product_id,
        cov_filepath,
        cov_line
    ),
    foreign key (product_id, cov_filepath, cov_line) references ResolvedLineCoverageStates (product_id, cov_filepath, cov_line) on delete cascade
);

create trigger LineCoverageInsertions
after insert on ResolvedLineCoverageStates
for each row
begin
    insert into AddedLineCoverage (
        product_id,
        cov_filepath,
        cov_file_hash,
        cov_line,
        cov_state
    )
    values (
        new.product_id,
        new.cov_filepath,
        new.cov_file_hash,
        new.cov_line,
        new.cov_state
    );
end;

create table RemovedLineCoverage (
    product_id text not null,
    cov_filepath text not null,
    cov_file_hash text,
    cov_line integer not null,
    cov_state integer not null,
    primary key (
        product_id,
        cov_filepath,
        cov_line
    )
);

create trigger LineCoverageDeletions
after delete on ResolvedLineCoverageStates
for each row
begin
    insert into RemovedLineCoverage (
        product_id,
        cov_filepath,
        cov_file_hash,
        cov_line,
        cov_state
    )
    values (
        old.product_id,
        old.cov_filepath,
        old.cov_file_hash,
        old.cov_line,
        old.cov_state
    );
end;

create table ChangedLineCoverage (
    product_id text not null,
    cov_filepath text not null,
    cov_file_hash text,
    cov_line integer not null,
    old_cov_state integer not null,
    primary key (
        product_id,
        cov_filepath,
        cov_line
    ),
    foreign key (product_id, cov_filepath, cov_line) references ResolvedLineCoverageStates (product_id, cov_filepath, cov_line) on delete cascade
);

create trigger LineCoverageChanges
after update on ResolvedLineCoverageStates
for each row
when (
    old.cov_state is distinct from new.cov_state
)
begin
    insert into ChangedLineCoverage (
        product_id,
        cov_filepath,
        cov_file_hash,
        cov_line,
        old_cov_state
    )
    values (
        old.product_id,
        old.cov_filepath,
        old.cov_file_hash,
        old.cov_line,
        old.cov_state
    );
end;

create table ResolvedLineCoverageTestStates (
    product_id text not null,
    cov_filepath text not null,
    cov_file_hash text,
    cov_line integer not null,
    test_state integer not null,
    primary key (
        product_id,
        cov_filepath,
        cov_line
    )
);

create table TraceCoveragePerTestRuns (
    product_id text not null,
    test_run_name text not null,
    filepath text not null,
    file_hash text not null,
    trace_start_line integer not null,
    trace_start_column integer not null,
    cov_line integer not null,
    cov_state integer not null,
    primary key (product_id, test_run_name, filepath, trace_start_line, trace_start_column, cov_line),
    foreign key (product_id, test_run_name, filepath, cov_line)
        references TestRunLineCoverage(product_id, test_run_name, cov_filepath, cov_line) on delete cascade,
    foreign key (product_id, filepath) references ProductRelatedHashedFiles (product_id, filepath) on delete cascade,
    foreign key (file_hash, trace_start_line, trace_start_column) references Traces(file_hash, start_line, start_column) on delete cascade
);

create view TracesCoveredByTestRuns as
select distinct
    product_id,
    test_run_name,
    filepath,
    file_hash,
    trace_start_line,
    trace_start_column
from TraceCoveragePerTestRuns
where cov_state = 1;

create table TraceCoveragePerTestCases (
    product_id text not null,
    test_run_name text not null,
    test_case_name text not null,
    filepath text not null,
    file_hash text not null,
    trace_start_line integer not null,
    trace_start_column integer not null,
    cov_line integer not null,
    cov_state integer not null,
    primary key (product_id, test_run_name, test_case_name, filepath, trace_start_line, trace_start_column, cov_line),
    foreign key (product_id, test_run_name, test_case_name, filepath, cov_line)
        references TestCaseLineCoverage(product_id, test_run_name, test_case_name, cov_filepath, cov_line) on delete cascade,
    foreign key (product_id, filepath) references ProductRelatedHashedFiles (product_id, filepath) on delete cascade,
    foreign key (file_hash, trace_start_line, trace_start_column) references Traces(file_hash, start_line, start_column) on delete cascade
);

create view TracesCoveredByTestCases as
select distinct
    product_id,
    test_run_name,
    test_case_name,
    filepath,
    file_hash,
    trace_start_line,
    trace_start_column
from TraceCoveragePerTestCases
where cov_state = 1;

create view TracedLineCoveredByTests as
select
    product_id,
    filepath,
    file_hash,
    trace_start_line,
    trace_start_column,
    cov_line
from TraceCoveragePerTestCases
where cov_state = 1
union
select
    product_id,
    filepath,
    file_hash,
    trace_start_line,
    trace_start_column,
    cov_line
from TraceCoveragePerTestRuns
where cov_state = 1;

-- Contains traces covered by tests.
create view TracesCoveredByTests as
select distinct
    product_id,
    filepath,
    file_hash,
    trace_start_line,
    trace_start_column
from TracedLineCoveredByTests;

create table CoverableLinesPerFilepath (
    product_id text not null,
    cov_filepath text not null,
    coverable_lines integer not null,
    primary key (product_id, cov_filepath),
    foreign key (product_id, cov_filepath) references ProductRelatedFiles (product_id, filepath) on delete cascade
);
