# mantra

[![crates.io](https://img.shields.io/crates/v/mantra.svg)](https://crates.io/crates/mantra)

**M**anuels **AN**forderungs-**TRA**cing (or **MAN**aged **TRA**cing)

*mantra* is a tool to keep track of requirements, their implementation state, and whether they have been verified.

While requirements define the intent, implementation and verifications define the actual state.
Requirements traceability is an approach to keep those sides synchronized,
by mapping requirements to their implementations and verifications.
This mapping then allows to aggregate the [state](docs/requirements/requirement.md#requirementstate-requirement-states) of requirements,
and has the benefit that navigating through a codebase becomes easier.

**Requirement states handled by *mantra*:**
- `verified` ... See [Verified requirements](docs/requirements/requirement.md#requirementstateverified-verified-requirements)
- `failed` ... See [Failed requirements](docs/requirements/requirement.md#requirementstatefailed-failed-requirements)
- `skipped` ... See [Skipped requirements](docs/requirements/requirement.md#requirementstateskipped-skipped-requirements)
- `unknown` ... See [Unknown requirements](docs/requirements/requirement.md#requirementstateunknown-unknown-requirements)
- `excluded` ... See [Excluded requirements](docs/requirements/requirement.md#requirementstateexcluded-excluded-requirements)
- `deprecated` ... See [Deprecated requirements](docs/requirements/requirement.md#requirementstatedeprecated-deprecated-requirements)
- `draft` ... See [Draft requirements](docs/requirements/requirement.md#requirementstatedraft-draft-requirements)
- `partially-verfied` ... See [Partially verified requirements](docs/requirements/requirement.md#requirementstatepartially-verified-partially-verified-requirements)
- `satisfied` ... See [Satisfied requirements](docs/requirements/requirement.md#requirementstatesatisfied-satisfied-requirements)

Since requirements may be structured in a hierarchical manner,
*mantra* consideres the states of children when resolving the state of their parents.
This hierarchical state transfer helps to reduce the effort to track high-level requirements directly,
because at best, only leaf requirements (those without children) must be traced explicitly.

**The usage flow of *mantra* is:**
1. Configure where *mantra* should collect data from
2. Add or modify requirements, giving each a unique ID
3. Implement requirements, optionally adding `satisfy` traces to requirements using their IDs
4. Create tests, adding `verify` traces to requirements using their IDs
5. Optional: Create manual reviews e.g. to verify hard-to-test requirements
6. Run `mantra collect`
7. Run `mantra report` to generate a requirements traceability report
8. Repeat from step 2 until the product is complete

For a quick overview of those steps, see the [getting-started section](#getting-started) below.
More details about using and configuring *mantra* may be found in the [docs/usage](docs/usage/README.md) folder.
The requirements for *mantra* itself are documented under [docs/requirements](docs/requirements/README.md).

**Note:** Currently, focus is on support for Rust code, but built-in support for other languages is planned.
If your language is not supported directly, you may create your own tooling that extracts relevant information
and converts it into a format *mantra* understands following *mantra*'s JSON schemas available at [schema-gen/generated](schema-gen/generated).

## Installation

*mantra* is a Rust tool with native C dependencies.

You will need the following dependencies to install *mantra*:

* A modern Rust toolchain (usually via [`rustup`](https://rustup.rs/))
  + The minimum supported rust version (MSRV) is listed in `mantra/Cargo.toml`
* A [modern native C compiler](https://docs.rs/cc/latest/cc/#compile-time-requirements) providing the `cc` binary (usually via `clang` or `gcc`)

*mantra* may then be installed:

```bash
cargo install --locked mantra
```

## Usage

This section provides a high-level overview to get you started using *mantra*.
For more details, take a look at the [docs/usage](docs/usage/README.md) folder.

In order to use *mantra* for Rust projects, you typically want the following prerequisites installed:

* [`cargo-nextest`](https://nexte.st/) to run tests and get a JUnit report (usually via `cargo install --locked cargo-nextest`)
* [`grcov`](https://github.com/mozilla/grcov/) to get code coverage data in the Cobertura format (usually via `cargo install --locked grcov`)

### Configuring *mantra*

By default, *mantra* looks for a `mantra.json5` located at the current working directory.
You may change this by explicitly setting a path via the `--config-filepath` argument.
Currently, *mantra* accepts either `JSON5`, `JSON`, or `TOML` as file format for the configuration file,
with the format being automatically detected based on the file extension.

The following configuration sets up a `mantra-demo` product for the `main` baseline (e.g. branch):

```json5
{
    products: [{
        name: "mantra-demo",
        base: "main",
        requirements: [{
            path: "reqs/",
            source: "schema",
        }],
        annotations: [{
            path: "./",
            source: "content",
            pattern: "*.rs"
        }],
        test_runs: [{
            path: "target/nextest/default",
            source: {
                test: {
                    format: "junit",
                    pattern: "*junit.xml",
                },
                coverage: {
                    format: "cobertura_loose",
                    pattern: "*cobertura.xml",
                }
            }
        }],
        reviews: [{
            path: "reviews/",
            source: "schema",
        }]
    }],
}
```

Based on this configuration, files defining requirements are expected to be located under the `reqs/` folder
following the `RequirementSchema`.
Annotations such as requirement traces are extracted from Rust code files located in the repository.
Test and code coverage results are expected under `target/nextest/default`, with test results following the [JUnit XML](https://llg.cubic.org/docs/junit/) format and code coverage being represented in the [Cobertura Loose XML](https://github.com/cobertura/cobertura/blob/master/cobertura/src/site/htdocs/xml/coverage-loose.dtd) format.
Files containing manual reviews are expected to be located under the `reviews/` folder
following the `ReviewSchema`.

More details related to *mantra*'s configuration file can be found under [docs/usage/configuration.md](docs/usage/configuration.md).

### Defining Requirements

Currently, requirements may be defined via JSON5 or TOML files following the `RequirementSchema`,
or via Markdown files following the *mantra* Markdown syntax.

#### Requirement Schema

To use the requirement schema as input format, set the requirement `source` to `schema` in the mantra configuration file.

```json5
{
    requirements: [{
        path: "reqs/",
        source: "schema",
    }]
}
```

The following content defines three requirements `gs-req-1`, `gs-req-2`, and `gs-req-1.sub-1` using the `RequirementSchema`:

```json5
{
    requirements: [{
        id: "gs-req-1",
        title: "First requirement",
        origin: "Custom field to state where the requirement originated from",
    },{
        id: "gs-req-2",
        title: "Second requirement",
        origin: "Some origin...",
        manual_verification: true,
    },{
        id: "gs-req-1.sub-1",
        title: "First sub-requirement",
        origin: {
            url: "example.com",
            accessed_on: "2026-06-22 12:00:00+1"
        },
        parents: [{ id: "gs-req-2" }],
        optional: true,
    }]
}
```

The first requirement `gs-req-1` lists all mandatory fields. The `id` is used to identify the requirement
throughout the collected data and must be unique per product.
The `origin` field allows to add an origin where the requirement was originally defined at,
which is common for projects working with issue trackers such as Jira.

The `gs-req-1.sub-1` requirement combines the two ways to set up a hierarchical structure in *mantra*
that allows to create non-cyclical relations between requirements.
Using the *dot-notation* style, the requirement is set as child of `gs-req-1`,
and `gs-req-2` is set as parent via the explicit `parents` list.
Although good practice would be to list `gs-req-1` in the `parents` list again to help readability,
it is not strictly required.

Besides the mandatory fields, `gs-req-2` also sets `manual_verification`,
which marks the requirement and its children to require manual verification via at least one review.
Marking `gs-req-1.sub-1` as `optional` tells *mantra* that parent requirements may be `verified`
even if `gs-req-1.sub-1` is not `verified`.

#### Markdown Syntax

To use the Markdown syntax as input format, set the requirement `source` to `markup` in the mantra configuration file.
This will look for Markdown files in the given path.

```json5
{
    requirements: [{
        path: "reqs/",
        source: "markup",
    }]
}
```

The Markdown syntax is built-up to define multiple requirements per file using a specific headings syntax as new definitions.

```md
# `req-1`: Requirement Title

- **Parents:** ["req-2"]
- **Some-Key:** "Some JSON5-like value"

Requirement description...

# `req-2`: Other Requirement

Description for the other requirement...
```

A requirement heading must start by enclosing the ID in `` ` ``backticks followed by a colon `:` and a heading title.
If a bullet list is below the heading, it is taken as key-value list for requirement properties.
Built-in keys such as `Parents`, `Manual`, `Deprecated`, `Exclude`, `Optional`, or `Replaces` are mapped to the related fields of the `RequirementSchema`.
Content after the heading and optional bullet list is treated as description and is taken until the next mantra heading is detected.

### Tracing Requirements in Code

Currently, *mantra* is only able to detect traces in Rust code that match the macros defined in the [mantra-macros](https://crates.io/crates/mantra-macros) crate.
Note that it is not required to use this crate, because trace detection is only based on macro names.
For other languages and file formats, external tools may convert extracted data into the
`AnnotationSchema`.

If you want to use the macros from [mantra-macros](https://crates.io/crates/mantra-macros),
add it to your Cargo.toml via

```sh
cargo add mantra-macros
```

To express relations between requirements and traces, *mantra* supports the following kinds:
- `clarifies` ... Use to trace data that provides additional information about a requirement e.g. diagrams
- `satisfies` ... Use to trace to implementations of a requirement
- `verifies` ... Use to trace to tests or assertions that verify a requirement
- `links` ... Plain trace to link to a requirement

The following code contains satisfying and verifying traces for `gs-req-1`:

```rust
#[mantra_macros::req_satisfied("gs-req-1")]
fn foo() -> bool {
    // ...
    true
}

#[test]
fn test_foo_1() {
    mantra_macros::assert_req!("gs-req-1" => foo(), "Verification using assert macro");
}

#[mantra_macros::req_test("gs-req-1")]
#[test]
fn test_foo_2() {
    core::assert!(foo(), "Verification using attribute macro");
}
```

### Mapping Requirements to Tests

*mantra* uses line coverage metrics collected from tests to detect if a requirement has been verified.
Consequently, a `verifies` trace alone is not enough to verify a requirement.
The benefit is that combining traces with line coverage allows users to choose between manual tracing effort and safety guarantees.
For example, if a `verifies` trace is set on a test and there is a code part with a `satisfies` trace to the same requirement, *mantra* checks if the test actually passed this code part.

For embedded Rust projects, you may want to take a look at [embsinth](https://github.com/ferrocene/embsinth),
which provides functionality for system and integration testing of embedded devices.
It offers a CLI cmd to `post-process` captured test results and convert it into the *mantra* `TestRunSchema`.

For standard Rust projects, a convenient way to get test and coverage results that are readable by *mantra*
is to use [cargo-nextest](https://nexte.st/) with the JUnit feature and [grcov](https://github.com/mozilla/grcov/) with the Cobertura output format.
See the `testcov` task in the `justfile` of the repository to see how this is set up for *mantra*.
This convenience layer is internally converted to the `TestRunSchema`, which external tools may target directly.

**Note:** Code coverage for Rust projects collected via `-Cinstrument-coverage` is only collected per binary.
Consequently, it is not possible to get code coverage results per test case, which worsens the safety guarantees
that *mantra* can verify.

### Write Reviews

Often, requirements cannot easily be tested automatically.
For such requirements, *mantra* allows to set the `manual_verification` flag
to explicitly state that this requirement must be verified manually in a review.
Besides verifying requirements, reviews may also be used to overwrite test results,
which is for example useful in case of flaky tests.

Currently, reviews can only be added following the `ReviewSchema`.
External tools may be used to extract data from other formats and convert to the schema.

The review below verifies the manual requirement `gs-req-2`:

```json5
{
    reviews: [{
        name: "First review",
        utc_date: "2026-05-17T17:00[Europe/Berlin]",
        authors: ["Manuel"],
        revisions: [{
            number: 1,
            authors: ["Manuel"],
            summary: "Initial review"
        }],
        requirements: [{
            id: "gs-req-2",
            rationale: "Verifying the requirement"
        }]
    }]
}
```

### Collect & Report

Once all data that should be collected by *mantra* is available, run

```sh
mantra collect
```

This will create a SQLite file in the current working directory that contains all collected data.
You may change the path to the SQLite file by setting the `--url` argument.
Running the command again will update the database and remove outdated data.

After collecting everything, run

```sh
mantra report --output-dir mantra-report/
```

This will store report output under `mantra-report`.
By default, the report format will be HTML and is built up like a static website with the entry point located at `mantra-report/index.html`.

Currently, *mantra* supports HTML and JSON as output formats. The JSON output is internally used
to generate the HTML report using Jinja2 templates.

# License

MIT Licensed
