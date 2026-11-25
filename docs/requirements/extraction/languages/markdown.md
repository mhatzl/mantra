# `markdown`: *mantra* specific syntax for Markdown content

Defines the syntax for Markdown formatted content to be detected by *mantra*.

## `markdown.requirement`: Requirements defined in the Markdown format

- **Parents:** ["requirement", "qa.ux"]

A simple Markdown based approach to define requirements must be supported,
to prevent the need for additional tools to define and manage requirements.
One Markdown file should allow to define multiple requirements,
to prevent the creation of many files containing only a few sentences,
which would likely lead to worse product navigation.
The approach must also allow to set the same information that may be given in the `exchange.requirement.schema`,
to serve as a proper alternative to external requirements management tools.

Markdown is chosen, because it is a well-known and simple markup language.

**Implementation Details:**

Requirements in Markdown files must adhere to the following rules for *mantra* to detect them:

- Only heading content is searched for the definition of a requirement
- A heading must start with a requirement ID that is enclosed in verbatim ticks
- One colon character is placed after the ending verbatim tick
- One space character separates the colon from the requirement title
- The requirement title contains at least one non-whitespace character
- An optional list of key-value properties may follow the heading
- All following lines are considered part of the requirement description until the next requirement definition is found

**Example:**

```
# `req_id`: Some Requirement Title

This is the requirement description.

# `req_id_2`: Another Requirement Title

- **Key:** "Value"

This is another requirement description.
```

### `markdown.requirement.origin`: Origin of a requirement in the Markdown format

- **Parents:** ["requirement.origin"]

The origin of a requirement in Markdown is the source span starting at the heading that defines the requirement
and ends at the next requirement heading or at end of content.

### `markdown.requirement.properties`: Specify additional properties for requirements in the Markdown format

- **Parents:** ["requirement.properties"]

It must be possible to specify additional properties of requirements in the Markdown format,
because the Markdown format must be feature complete with all other requirement collection approaches.

**Implementation Details:**

Properties of requirements may be added directly after the requirement heading, in the form of a Markdown list of key-value pairs adhering to the following rules:

- Each list entry has a valid key-value pair
- Every key has at least one non-whitespace character and is separated by one colon character from the value
- Each key including the colon separator may be surrounded by two asterisks to make the key bold
- Every value has at least one non-whitespace character
- Value parts of keys that are unknown to `mantra` are parsed following JSON5 syntax

#### `markdown.requirement.mult_parents`: Specify multiple parents in the Markdown format

- **Parents:** ["requirement.hierarchy.mult_parents", "markdown.requirement.properties"]

Multiple parents may be specified using the key `Parents` in the property list.
The key is case insensitive and must allow the case insensitive alias `Parent`.

The value must be a comma-separated list of requirement IDs that is enclosed in square brackets.
Each ID in the list must be enclosed in double quotes.

**Example:**

```
Parents: ["requirement.hierarchy.mult_parents", "requirement.properties"]
```

#### `markdown.requirement.mult_children`: Specify multiple children in the Markdown format

- **Parents:** ["requirement.hierarchy.mult_children", "markdown.requirement.properties"]

Multiple children may be specified using the key `Children` in the property list.
The key is case insensitive and must allow the case insensitive alias `Child`.

The value must be a comma-separated list of requirement IDs that is enclosed in square brackets.
Each ID in the list must be enclosed in double quotes.

**Example:**

```
Children: ["requirement.hierarchy.mult_children", "requirement.properties"]
```

#### `markdown.requirement.optional-relation`: Specify optional relationships in the Markdown format

- **Parents:** ["requirement.hierarchy.optional", "markdown.requirement.properties"]

Optional relationships may be set using the object notation for requirement relations.

**Example:**

```
Parents: [{ id: "requirement.hierarchy.mult_parents", optional: true }]
```

### `markdown.requirement.manual`: Mark requirements to require manual verification in the Markdown format

- **Parents:** ["requirement.manual", "markdown.requirement.properties"]

It must be possible to mark requirements to require manual verification in the Markdown format.

**Implementation Details:**

The case insensitive key `Manuel Verification` may be used to mark requirements to require manual verification
using case insensitive `true` or `false` as values.

**Note:** `Manuel Verification` is quite long, so offer `Manual` as an alternative.

```
# `req_id`: Some Requirement

- **Manual Verification**: true

# `req_id_2`: Another Requirement Title

- **Manual**: true
```

### `markdown.requirement.optional`: Mark requirements as optional in the Markdown format

- **Parents:** ["requirement.optional", "markdown.requirement.properties"]

It must be possible to mark requirements as optional in the Markdown wiki format.

**Implementation Details:**

The case insensitive key `Optional` may be used to mark requirements as optional
using case insensitive `true` or `false` as values.

```
# `req_id`: Some Requirement

- **Optional**: true
```

### `markdown.requirement.optional.specific-parents`: Optional only for specific parents

- **Parents:** ["requirement.optional.specific-parents"]

Optional parent/child relations must be set in the `Parents` or `Children` property entries.
For this, relations are set as JSON5 object instead of strings.
The mandatory `id` field is the parent ID and the `optional` field may be set to `true` or `false`.
If it is not set, the optional state is derived as defined in `requirement.optional.propagation`.

```
Parents: [{ id: "requirement.hierarchy.mult_parents", optional: true }]
```

### `markdown.requirement.deprecate`: Mark requirements as deprecated

- **Parents:** ["requirement.deprecate", "markdown.requirement.properties"]

It must be possible to mark requirements as deprecated in the Markdown format.

**Implementation Details:**

The case insensitive key `Deprecated` may be used to mark requirements as deprecated
using case insensitive `true` or `false` as values.

```
# `req_id`: Some Requirement

- **Deprecated**: true
```

### `markdown.requirement.exclude`: Mark requirements as excluded

- **Parents:** ["requirement.exclude", "markdown.requirement.properties"]

It must be possible to mark requirements as excluded in the Markdown format.

**Implementation Details:**

The case insensitive key `Exclude` may be used to mark requirements as excluded
using case insensitive `true` or `false` as values.

```
# `req_id`: Some Requirement

- **Exclude**: true
```

### `markdown.requirement.draft`: Mark requirements as draft

- **Parents:** ["requirement.draft", "markdown.requirement.properties"]

It must be possible to mark requirements as draft in the Markdown format.

**Implementation Details:**

The case insensitive key `Draft` may be used to mark requirements as draft
using case insensitive `true` or `false` as values.

```
# `req_id`: Some Requirement

- **Draft**: true
```
