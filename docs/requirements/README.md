# *mantra* Requirements

This section contains the requirements for *mantra*.

## Requirements Overview

**High-Level Requirements:**

- ["analyze"](analyze.md) ... Contains requirements about analyzing trace and coverage data
- ["annotation"](annotation.md) ... Contains requirements about *mantra* annotations in files
- ["changes"](changes.md) ... Contains requirements about tracking changes to collected data in *mantra*
- ["collect"](collect.md) ... Contains requirements about collecting data for *mantra*
- ["exchange"](exchange.md) ... Contains requirements about exchanging information with external tools
- ["extract"](extraction/README.md) ... Contains requirements about extracting *mantra* information from files
- ["goals"](goals.md) ... Contains the high level goals of *mantra*
- ["non-goals"](non-goals.md) ... Contains the explicit non-goals of *mantra*
- ["qa"](qa.md) ... Contains requirements about general quality assurance
- ["product"](product.md) ... Contains requirements about products and their relation with requirements
- ["report"](report.md) ... Contains requirements for reports from collected data
- ["requirement"](requirement.md) ... Contains requirements about defining requirements, their relations, and how *mantra* resolved their states
- ["review"](review.md) ... Contains requirements about collecting review data
- ["usage"](usage/README.md) ... Contains requirements about the usage of *mantra*
- ["verification"](verification.md) ... Contains requirements about collecting verification data

## Definition of Ready

A requirement may be considered **ready** if it fulfills the following statements:

- **General:**

  - The related product and parent requirements are clear for the requirement
  - The ID for the requirement is decided and unique inside the product
  - All currently raised concerns by stakeholders are resolved
  - Active quality assurance requirements were considered (see ["qa"](5-REQ-qa))

- **For high-level requirements:**

  In general, it is difficult to state if a high-level requirement is **ready**,
  because it is mostly implicitly defined by its sub-requirements.

  As a guideline, consider the following statements to determine if a high-level requirement is **ready**:

  - The intent of the requirement is covered by existing sub-requirements
  - All sub-requirements fulfill their Definition of Ready

- **For low-level requirements:**

  - At least one developer understands how to implement it
  - The scope of the requirement is small enough that only few traces to artifacts are needed

  **Note:** If the requirement does not fulfill these statements, consider creating sub-requirements for it.
