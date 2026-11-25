# `report`: Reports

As a product owner, I want to be able to generate various reports that show the states of existing requirements,
because these reports help to track product development.

## `report.base`: Select which collected data is part of a report

*mantra* must provide options to define what product's and what product baselines must be used when generating a traceability report.

## `report.product_data`: Show product information in the report

*mantra* must be able to display the following product related information in a report:
- name ... The name of a product
- base ... The development base for collected data

*mantra* should be able to display the following product related information in a report:
- version ... The version of a product
- homepage ... The URL of the homepage of a product
- repository ... The URL of the repository of a product
- license ... The license of a product

*mantra* should allow to display additional metadata
related to a product in custom reports.

## `report.formats`: Supported report formats

The following report formats must be supported by *mantra*:

- Markdown
- HTML
- JSON
- PDF

### `report.formats.json`: JSON report format

The JSON report format must have a fixed schema to ensure stability
for other tools to consume the report.

## `report.custom`: Custom reports

*mantra* is not able to know what information is relevant for product.
Therefore, *mantra* should provide a way to create custom reports using information collected by *mantra*.
Enough information should be provided by *mantra* per default, so most reports may be created using simple templates.

**Note:** The JSON report format cannot be customized due to requirement `report.formats.json`.

## `report.default`: Default report

A default report must be integrated into *mantra*, so users do not need to create
their own template.
The default report should cover most requested use cases of a traceability report.

TODO: what is needed to cover most use cases?

## `report.coverage`: Visualize collected coverage data

*mantra* should provide a dedicated coverage report
that shows metrics per file and element.
This should help to detect weaknesses in the test coverage of specific elements.

### `report.coverage.content`: Show content linked to coverage data

*mantra* should be able to display the actual content of an element and highlight covered lines, because it helps to visualize lines missing coverage.

## `report.validate`: Validate collected data before generating a report

The collected data and any additional data used to generate a report must be validated to ensure correctness.
For example, content of elements may not be stored in mantra but retrieved locally, but to ensure correctness,
the file hash when generating a report must match the hash stored in *mantra*.
