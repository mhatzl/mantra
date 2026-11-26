# `verification`: Collect verification data

As a product owner, I want to ensure that implemented requirements are verified automatically if possible,
because it ensures that an implementation is not just a claim and ensures that the implementation remains correct across changes.
Providing verification evidence is also required by safety-critical standards.
To represent this information in traceability reports, *mantra* must be able to store this data.

## `verification.verification_run`: Store verification run data

Multiple verifications may be grouped inside one verification run.
This is similar to a test suite, proof session, or measurement campaign,
but verification runs represent the execution of those at a specific date and time.

### `verification.verification_run.origin`: Store the origin of the verification run data

The origin of a verification run must be stored in *mantra*,
but the storage format should stay flexible to allow different origin variants.
For example, verification runs could have local files or URLs as origins.

### `verification.verification_run.id`: Identifier of a verification run

The name of the test run must be used as unique identifier.
A verification run may be executed multiple times, but only one run may be given per collection,
overwriting previously collected results of the run.

**Note:** A warning must be raised if the execution timestamp of the newly collected run is older than the already collected one.

### `verification.verification_run.date`: Date of a verification run

A verification run represents the execution of e.g. a test suite at a particular date and time.
Storing this date and time is important evidence especially for safety-critical assessments.

The name of a verification run is used as identifier,
and therefore only one execution of a verification run may be stored in *mantra*.

### `verification.verification_run.metadata`: Metadata of a verification run

The verification run metadata is specific to the used verification tool, domain, and other factors,
so it must be possible to store arbitrary information in *mantra*,
but still be able to access the data for the report generation.
e.g. enabled feature flags, target the tests were run on, ...

### `verification.verification_run.nested`: Allow nested verification runs

It must be possible to build a hierarchy of verification runs,
because runs may be split up into multiple groups e.g. per package or module.

Since a verification run and verification group would essentially contain the same information
with the exception of a group requiring a parent verification run,
it is simpler to allow nesting verification runs.

The number of verification cases of a verification run must be the sum of all verification cases directly linked to the verification run
plus the number of verification cases of all nested verification runs.

However, verification runs must only have one parent, so tree shaped,
and must only map to one product.
This keeps verification evidence product scoped and reduces complexity when resolving the state of verification runs.

**Implementation Details:**

Nested verification runs are handled similar to the requirements hierarchy,
by having a verification run hierarchy table but only one product ID.

#### `verification.verification_run.nested.no_cycle`: Prevent cyclical dependencies in nested verification runs

Cyclical dependencies between verification runs must not be allowed and must be prevented in *mantra* internally.

## `verification.verification_case`: Store test case data

A test case must be part of a test run, and must be uniquely identified within the test run.

### `verification.verification_case.state`: State of a verification case

The state of a verification case must be one of the following:

- `passed`: The verification case passed
- `failed`: The verification case failed
- `skipped`: The verification case was not executed in the related verification run
- `unknown`: The outcome of a verification case is unknown (e.g. cancelled during execution)

#### `verification.verification_case.state.reason`: Reason for the state of a verification case

For state `skipped`, the reason for skipping the verification case must be stored in *mantra* if such a reason exists in the provided data.

#### `verification.verification_case.state.unknown`: Unknown state of a verification case

If a verification case is neither `passed`, `failed`, nor `skipped`, the state must be marked as `unknown`.
An `unknown` state must be treated like `failed` in the aggregation of requirement states.

### `verification.verification_case.id`: Identifier of the verification case

The name of a verification case must be used as unique identifier per verification run.
Verification tools must ensure that the name is unique per verification run,
and *mantra* must report an error if this is violated.

### `verification.verification_case.defined_location`: Optional location the verification case is defined at

The optional location a verification case may be defined at consists of the filepath and source span the verification case is defined at.
For *mantra* to link traces to verification cases, the filepaths of traces and verification cases must use the same relative path origin.
Storing filepaths as absolute paths would prevent the database or reports from being portable.

### `verification.verification_case.metadata`: Metadata of the verification case

The metadata of a verification case is likely domain, product, and company specific,
so it must be possible to store arbitrary information in *mantra*,
but still be able to access the data for the report generation.
e.g. logs, pre-/post-conditions, description, etc.

## `verification.coverage`: Store coverage data

Code coverage data must be associated with verification runs or verification cases to know if a
requirement was successfully covered by one or more verifications.

**Note:** Preferably, the code coverage data should be linked per verification case to get the most
accurate requirement coverage, but not all verification tools and formats support this fine grained coverage control.

### `verification.coverage.trace_mapping`: Map traces to code coverage of verifications

Detecting if a requirement was covered by a verification is possible my mapping
the source spans of linked traces with the covered regions of the verification.
Covered regions refer to LLVM's [code regions](https://llvm.org/docs/CoverageMappingFormat.html#mapping-region).

#### `verification.coverage.trace_mapping.vcs`: Map trace and code coverage data when knowing the VCS ident

If a VCS identifier is provided for verification results and code coverage metrics,
*mantra* must validate that traces were collected for this VCS ident,
and map coverage metrics to entries related to this VCS ident.

#### `verification.coverage.trace_mapping.use_hash`: Map trace and code coverage data when knowing file hashes

If file hashes are provided for verification results and code coverage metrics,
*mantra* must validate that traces were collected for those file hashes,
and map coverage metrics to those file entries.

#### `verification.coverage.trace_mapping.no_hash`: Map trace and code coverage data without knowing file hashes

If a file hash is not provided for verification results and code coverage metrics,
*mantra* should map coverage metrics to the file hash collected in the same collection.

#### `verification.coverage.trace_mapping.filepath`: Same relative filepath origin

For the trace and code coverage mapping to work, the filepaths of traces and coverage data must use the same relative path origin.
Storing filepaths as absolute paths would prevent the database or reports from being portable.

#### `verification.coverage.trace_mapping.line_number`: Line numbering

The line numbers for coverage data must start at one for the first line
to match with line numbers of traces.

## `verification.static_approx`: Statically approximated requirement coverage

It should be possible to use static code analysis to approximate requirement coverage of verification cases
without executing the verification case.
This improves *mantra*'s usability, because covered requirements could already be
displayed while writing a verification case.
