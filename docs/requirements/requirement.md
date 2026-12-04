# `requirement`: Requirements

Requirement information must be stored in *mantra*, and it must be possible to uniquely identify them,
because requirements are a fundamental part of *mantra*, and identification is needed to trace/verify requirements.

## `requirement.id`: Requirement ID

Every requirement must have a unique ID assigned to it,
because some way of identification is needed to reference requirements.

**Note:** The ID should already tell developers what the requirement is roughly about to help identify the correct requirement to trace.

### `requirement.id.sub_req`: Sub-requirements for high-level requirements

- **Parents:** ["requirement.hierarchy"]

Requirement IDs should allow to create simple requirement hierarchies that are easy to understand and navigate,
because most systems/projects have high-level requirements that are then broken up into smaller low-level requirements.

**Implementation details:**

Sub-requirement IDs may be separated by `.` from parent IDs.
This creates the impression of a *dot-notation* used in many programming languages,
which should improve familiarity for developers.

**Example:** `parent_req.sub_req`

**Note:** IDs should not contain whitespace to improve the readability of this *dot-notation*.

### `requirement.id.restrictions`: Restrict allowed characters to use for IDs

An ID must not contain the characters `.`, `"`, `'`, `,`, `` ` ``, `;`, `<`, `>`.

- `.` is used to create requirement hierarchies (see [req("req.id.sub_req")])
- `"` is used to wrap requirement IDs in *mantra*'s common trace pattern (see [req("trace.collect.auto.pattern")])
- `'` could be confused with double quotes
- `,` is used to set multiple IDs in one trace (see [req("trace.collect.auto.pattern")])
- `` ` `` is used to wrap IDs based on Markdown syntax (see [req("req.collect.wiki")])
- `;` is used as separator between requirement IDs and trace properties in *mantra*'s common trace pattern (see [req("trace.collect.auto.pattern")])
- `<`, `>` would potentially break the HTML report without sanitizing every ID (see [req("report.formats")])

## `requirement.hierarchy`: Requirements hierarchy

It must be possible to store a requirements hierarchy in *mantra*,
because hierarchical relations between requirements is common in projects.

### `requirement.hierarchy.mult_parents`: Allow multiple parents for one requirement

It must be possible to set multiple parent requirements, because it might not always
be feasible to create single-parent hierarchies.
e.g. API-Authentication may affect multiple routes.

### `requirement.hierarchy.mult_children`: Allow multiple children for one requirement

It must be possible to set multiple child requirements, because it might not always
be feasible to set the relations between requirements in the child via the `Parents` field.
e.g. pre-defined set of requirements based on a template

### `requirement.hierarchy.no_cycle`: Prevent cyclical hierarchies

A requirement hierarchy must not contain cycles, because this would break transitive relations.

### `requirement.hierarchy.optional`: Allow requirement relationships to be optional

- **Parents:** ["requirement.optional"]

It should be possible to mark relationships between specific requirements as optional.
Since `optional` otherwise can only be set per requirement and is inherited from parents,
it would otherwise not be possible to mark specific relationships between requirements to be optional.

### `requirement.hierarchy.states`: Hierarchical state propagation

- **Parents:** ["requirement.state"]

The requirement hierarchy must affect the state of a requirement,
because fulfilling a requirement depends on the state of its children.

## `requirement.origin`: Save the origin of a requirement

As a product owner or developer, I want to know where a requirement is defined,
in case I want to modify the requirement, or find out more about it.

## `requirement.title`: Save the title of a requirement

The title of a requirement must be stored in *mantra*,
because it likely provides a better overview compared to the ID of a requirement,
but is shorter than the description.

## `requirement.kind`: Save the kind of a requirement

The kind of a requirement must be stored in *mantra*,
because it allows to group requirements.
*mantra* must not enforce or limit allowed kinds or base analysis on them,
because organizations, standards and products may define their own set of allowed and used kinds.

## `requirement.description`: Save the description of a requirement

The description of a requirement must be stored in *mantra*,
because it improves change detection and enables the creation of more detailed traceability reports.

## `requirement.properties`: Allow additional properties for requirements

It must be possible to specify additional properties for requirements that are not handled by *mantra*,
because requirements may have properties that are only relevant for a specific project or company.

## `requirement.manual`: Mark requirements to require manual verification

It must be possible to flag requirements to require manual verification,
because such requirements might not be traceable to specific lines in related artifacts,
or automated testing might not be enough or not possible.

### `requirement.manual.propagation`: Manual propagates to children

- **Parents:** ["requirement.hierarchy"]

If all parents of a requirement are manual, a requirement must also be set to manual,
unless the requirement is explicitly set to `manual: false`.
If the requirement itself is not explicitly set to manual, it's manual state should be shown as `inherited`.

## `requirement.optional`: Optional requirements

It must be possible to set requirements as optional, because they might not be critical for a product,
but satisfying them might for example increase the quality of a product.

### `requirement.optional.propagation`: Optional propagates to children

- **Parents:** ["requirement.hierarchy"]

If all parents of a requirement are optional, a requirement must also be set to optional,
unless the requirement is explicitly set to `optional: false`.
If the requirement itself is not explicitly set to optional, it's optional state should be shown as `inherited`.

### `requirement.optional.specific-parents`: Optional only for specific parents

- **Parents:** ["requirement.hierarchy"]

Requirements may only be optional for specific parents.
Therefore, it must be possible to state if a child is optional in the parent/child relation setting.

## `requirement.deprecate`: Deprecate requirements

It must be possible to deprecate requirements, because they might be outdated or superseded by newer requirements at some point.

### `requirement.deprecate.propagation`: Deprecation propagates to children

- **Parents:** ["requirement.hierarchy"]

If all parents of a requirement are deprecated, a requirement must also be set to deprecated,
unless the requirement is explicitly set to `deprecate: false`.
If the requirement itself is not explicitly set to deprecated, it's deprecated state should be shown as `inherited`.

## `requirement.exclude`: Exclude requirements

It must be possible to exclude requirements from a product, because they might not be relevant for a product but are listed for completeness.

### `requirement.exclude.propagation`: Exclude propagates to children

- **Parents:** ["requirement.hierarchy"]

If all parents of a requirement are excluded, a requirement must also be set to be excluded,
unless the requirement is explicitly set to `exclude: false`.
If the requirement itself is not explicitly set to be excluded, it's excluded state should be shown as `inherited`.

## `requirement.draft`: Draft requirements

It must be possible to set requirements to *draft*, because they might not be ready to be implemented yet.

### `requirement.draft.propagation`: Draft propagates to children

- **Parents:** ["requirement.hierarchy"]

If all parents of a requirement are draft, a requirement must also be set to draft,
unless the requirement is explicitly set to `draft: false`.
If the requirement itself is not explicitly set to draft, it's draft state should be shown as `inherited`.

## `requirement.state`: Requirement states

Every requirement has a state that must be based on the collected information.
The state of all requirements may then be used to estimate the development state.

**Requirements in *mantra* may be in one of the following states:**
- `verified`
- `failed`
- `skipped`
- `unknown`
- `excluded`
- `deprecated`
- `draft`
- `partially-verfied`
- `satisfied`

### `requirement.state.verified`: Verified requirements

For a requirement to be considered verified, it must fulfill:
- The requirement is not in excluded, deprecated, draft, failed, or skipped state
- Manual requirements are verified by at least one review
- All non-optional, non-draft, non-excluded, non-deprecated children are verified
- If it has only optional requirements, at least one is verified
- For non-manual requirements, a passing verification covers the requirement either by:
  - Requirement directly mapped to a verification case
  - Verifying trace covered by a verification and no satisfying trace exists
  - Every verification covering a verifying trace at least covers one satisfying trace

### `requirement.state.failed`: Failed requirements

For a requirement to be considered failed:
- The requirement is not in excluded, deprecated, or draft state
- At least one test covering the requirement or one of its non-excluded, non-deprecated children failed

### `requirement.state.skipped`: Skipped requirements

For a requirement to be considered skipped:
- The requirement is not in excluded, deprecated, draft, or failed state
- At least one test covering the requirement or one of its non-optional, non-excluded, non-deprecated children was skipped

### `requirement.state.unknown`: Unknown requirements

For a requirement to be considered unknown, it must fulfill:
- The requirement is not in excluded, deprecated, draft, failed, or skipped state
- The conditions for verification were not fulfilled

### `requirement.state.excluded`: Excluded requirements

For a requirement to be considered excluded, it must fulfill:
- The requirement or all of its parents were marked as excluded
- The requirement itself was not explicitly set to `exclude: false`

### `requirement.state.deprecated`: Deprecated requirements

For a requirement to be considered deprecated, it must fulfill:
- The requirement or all of its parents were marked as deprecated
- The requirement itself was not explicitly set to `deprecated: false`

### `requirement.state.draft`: Draft requirements

For a requirement to be considered draft, it must fulfill:
- The requirement or all of its parents were marked as draft
- The requirement itself was not explicitly set to `optional: false`

### `requirement.state.partially-verified`: Partially verified requirements

For a requirement to be considered partially verified, it must fulfill:
- The requirement is not in excluded, deprecated, draft, failed, or skipped state
- The requirement requires manual verification, has no related review, and a verification run that verifies the requirement
- At least one child or the requirement itself is verified, but at least one non-optional child is not verified

### `requirement.state.satisfied`: Satisfied requirements

For a requirement to be considered satisfied, it must fulfill:
- The requirement is not in excluded, deprecated, draft, failed, skipped, partially-verified, or verified state
- Marked as `manual` and have at least one review, or non-manual and have at least one `satisfy` trace
