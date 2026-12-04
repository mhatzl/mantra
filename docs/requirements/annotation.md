# `annotation`: *mantra* Annotation

*mantra* must be able to handle and extract annotations that link artifacts to *mantra*.
Artifacts such as source code, drawings or other schematics have their own defined syntax.
To be able to map between requirements and such artifacts, *mantra* must be able to
detect and extract *mantra* related annotations from the artifact source.
Such annotation information must also be definable externally, because not all artifacts may allow annotations in their source content,
or modification may be prohibited due to content *freeze*.

## `annotation.trace`: Trace requirements

Tracing requirements down to code level provides better overview of the project status,
and helps with impact analysis. It is also mandatory to achieve certain certifications.

Focus is on traces between requirements and code,
but a requirement hierarchy may be passed to *mantra*
to detect transitive relations between requirements and artifacts.

## `annotation.trace.req_id`: Use the requirement ID for traces

- **Parents:** ["requirement.id"]

The requirement ID must be used for tracing, because the ID uniquely identifies a requirement.

## `annotation.trace.origin`: Origin of requirement traces

To know where a trace is located in a text file, the filepath and source span must be stored.
This information helps developers with project navigation, and is needed for *coverage* analysis
and certification.

The trace origin must be used as unique identifier of a trace,
because filepath and source span is the most basic form of location in a text file.

The line numbers must start at one for the first line in a text file.

## `annotation.trace.mult_reqs`: Trace more than one requirement at same origin

More than one requirement may affect the same code.
Therefore, it must be possible to specify more than one requirement at the same origin.

## `annotation.trace.kind`: Kind of a trace

A trace must be assigned to one of the following kinds:

- **Clarifies**

  Traces of kind `clarifies` may be used to link documents, diagrams, or other artifacts
  that provide more details and rationale for the traced requirements.

- **Satisfies**

  Traces of kind `satisfies` may be used to link to code sections or other artifacts
  that implement the traced requirements.

- **Verifies**

  Traces of kind `verifies` may be used to link to tests, assertions, or other artifacts
  that verify the traced requirements.

- **Links**

  Traces of kind `links` may be used to indicate that a trace links to a requirement,
  but does not add any information to clarify, satisfy, or verify the requirement.

## `annotation.trace.properties`: Properties of a trace

A trace may have properties that further describe the trace.
*mantra* must be able to store trace properties that are not used by *mantra* itself,
because companies and products may define their own custom trace properties.


### `annotation.trace.pattern`: Pattern to detect traces

To improve consistency across artifact content on how to specify traces,
a default pattern must be defined and the functionality to detect this pattern must be exposed by *mantra* to be usable by third parties.

**Default Pattern Rules:**
- A trace starts with one open angle bracket `[`
- Followed by the trace kind
  - `req_satisfy` ... satisfy trace
  - `req` ... shorthand for `req_satisfy`
  - `req_verify` ... verify trace
  - `req_test` ... alias for verify trace to be used for test cases
  - `req_clarify` ... clarify trace
  - `req_link` ... link/note trace; for plain references without attached relation
- One open parentheses `(` after the trace kind starts the "requirement/trace properties" scope
- A requirement primary key must either be the requirement ID surrounded by double quotes `"`, or a [JSON5 object](https://spec.json5.org/#prod-JSON5Object) with keys `id` for the requirement ID and `product_id` for the product ID
- Additional requirements may be given and separated by one comma `,`
- After the last requirement ID, trace properties may be set after a semicolon `;`
- A trace property key must be a valid [JSON5 member name](https://spec.json5.org/#prod-JSON5MemberName) separated by one colon `:` from its [JSON5 value](https://spec.json5.org/#values).
- Additional trace properties may be given and separated by one comma `,`
- One closing parentheses `)` ends the "requirement/trace properties" scope
- One closing angle bracket `]` ends the trace

**Note:** Whitespace between each pattern rule is optional.

**Examples:**

```
[req_verify("first-id", "second-id.123"; prop_key: "critical-property", prop_list: [123, 456], prop_obj: { inner_key: "some value" })]
```

## `annotation.trace.code_block`: Link trace to code block

A trace may be linked to a code block such as a loop or statement.
Therefore, *mantra* must be able to store trace information linked to code blocks that have no associated identifier or definition.

### `annotation.trace.code_block.span`: Associated source span of a code block

A trace set on a code block in a programming language affects the full span of the code block.
This source span must be stored in *mantra* to connect code coverage data with traces.

**Example:**

The trace below has the related code span that starts at the comment and ends at the end of the enclosed body of the `if` block.

```rust
// [req("spanning_trace")]
if some_condition {
    // ...
}
```

## `annotation.item`: Detect language items

Items in a programming language may be added to *mantra* to map traces to the item spans.
This allows mapping coverage data to items, and to resolve references between items.
References between items may then be used to resolve indirect coverage for example structs and constants.

### `annotation.item.ident`: Fully qualified identifiers of an item

Fully qualified identifiers of an item may be stored together
with the trace to improve the readability of the traceability report.

**Note:** Depending on the build configuration, several identifiers may map to the same item.

**Example:**

```rust
#[req("spanning_trace")]
fn some_fn() {
    // ...
}
```

### `annotation.item.kind`: Optional item kind

The kind of the item should be stored in *mantra* to improve static analysis.

For better interoperability, only the following kinds are allowed with the entry number representing their associated value:

1. `test` ... For a test case
2. `mod` ... For a module, package, or other general grouping elements
3. `fn` ... For a function or method
4. `var` ... For a variable or static
5. `const` ... For a constant
6. `type` ... For a type definition (e.g. `struct`, `enum`, `type`, `class`)
7. `field` ... For a field or property of a type
8. `trait` ... For a trait, interface, or other abstract type

The special kind `other` with value `0` is used as a placeholder for items that do not fit into the predefined categories.

### `annotation.item.span`: Associated source span of an item

Items may have a span in the content the item information is extracted from.
For programming languages, a span must cover related comments, definition and optional body of an item.
This source span must be stored in *mantra* to connect code coverage data with items and therefore indirectly with traces.

**Example:**

The `some_fn` function spans all five lines,
including the attribute macro and doc-comment.

```rust
/// Example function with an attribute requirement trace.
#[req("spanning_trace")]
fn some_fn() {
    // ...
}
```
