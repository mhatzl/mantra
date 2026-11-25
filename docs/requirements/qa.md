# `qa`: Quality Assurance

*QA* requirements help to ensure a high quality.

**Note:** General *QA* requirements affect the overall architecture and implementation of a project, because they are not specific to a feature/functionality.
Therefore, these requirements must be considered for every existing or new feature/functionality, as long as these *QA* requirements are not *deprecated*.

**Note:** Only general *QA* requirements should be part of this requirement group. *QA* requirements that are specific to a requirement group should be added to a *qa* requirement subgroup for this feature.

## `qa.DoD`: Have a "Definition of Done" for requirements

A "Definition of Done" is used to ensure consistent quality for new implementations.
Issues may add additional content to the general "Definition of Done".

## `qa.pipeline`: Pipeline to ensure a high library quality

A QA pipeline that is run on every PR and push to *main* ensures higher code quality.\
Running pipeline steps in a defined sequence prevents unnecessary checks, which improves sustainability (see: [`qa.sustain`](#qasustain-consider-sustainability-during-design-and-development)).

The QA pipeline must consist of at least the following steps:

1. `style`: Ensure consistent formatting

   `cargo fmt` is used to ensure consistent code styling, and reduces review times, because code can be formatted automatically.

2. `lint`: Ensure good coding standard

   `cargo clippy` is used as linter to ensure good code quality.

3. `build`: Ensure *mantra* builds

   `cargo build` is used to ensure that the code still compiles.

4. `tests`: Ensure tests still pass

   `cargo test` is used to run all *mantra* tests.

## `qa.dogfood`: Use *mantra* to develop *mantra*

Define requirements, trace requirements, gather verification and review information,
,collect everything by mantra and then generate a report.
This allows to use *mantra* for the development of *mantra* itself.

## `qa.ux`: Experience using *mantra*

Using *mantra* must be simple and as little distracting as possible for developers and product managers.
Therefore, the user experience must be considered during development, especially on user-facing functionality.
