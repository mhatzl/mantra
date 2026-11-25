## Overall Architecture

```mermaid
flowchart LR  
    MantraCfg@{ shape: doc, label: "mantra.json5"}

    ReqJson@{ shape: docs, label: "Optional: Requirements
    [JSON RequirementSchema]"}

    AnnotationJson@{ shape: docs, label: "Optional: Annotations
    [JSON AnnotationSchema]"}

    TestRunJson@{ shape: docs, label: "Optional: Test Runs
    [JSON TestRunSchema]"}

    ReviewJson@{ shape: docs, label: "Optional: Reviews
    [JSON ReviewSchema]"}

    Mantra["mantra
    CLI Tool"]

    db[("mantra.db
    SQLite")]

    MantraCfg-->|"Configuration"|Mantra
    ReqJson-->|mantra collect|Mantra
    AnnotationJson-->|mantra collect|Mantra
    TestRunJson-->|mantra collect|Mantra
    ReviewJson-->|mantra collect|Mantra

    Mantra<-->|"Collected Data"|db

    Report@{ shape: docs, label: "Reports
    [HTML, JSON]"}

    Mantra-->|"mantra report"|Report
```

### Main *mantra* Commands

- `mantra collect`

  Used to collect traceability information.
  The command uses the configuration in `mantra.json5` to know what files/folders to search for information.

  The result is a SQLite database that contains all collected traceability information.

- `mantra report`

  Used to generate a (custom) traceability report.
  Supported output formats are currently only HTML and JSON.

  The Tera templating engine is used to generate HTML reports.
  It is possible to provide custom templates that may access the data from the JSON report.

### Annotation Collection

Annotation collection is integrated into *mantra* for Rust files.
It uses [tree-sitter](https://tree-sitter.github.io/tree-sitter/index.html) to create a generic AST per file,
and retrieve advanced annotation information, such as associated code elements and spans of requirement traces.
The syntax to detect annotations in Rust is specified under the [req_link("lang.rust")](requirements/extraction/lang.md) requirement.

For file types not supported by *mantra*'s built-in annotation detection,
annotations may be added via JSON5 files adhering to the `AnnotationSchema`.
This allows to use external tools in case *mantra*'s built-in annotation detection and collection is not sufficient.

The associated span information that is collected with the tree-sitter approach
enables *mantra* to combine code coverage data from tests with the collected annotations
to calculate the requirement coverage.
