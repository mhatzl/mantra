# `exchange`: Exchange information

As a user, I want to be able to exchange collected information between *mantra* and other tools.

## `exchange.versioned`: Use semantic versioned schemas

All schemas used to exchange information between *mantra* and other tools must follow semantic versioning,
and each schema must include a version field at the top level, so *mantra* or other tools know which version of the schema should be used to exchange information.

## `exchange.requirement`: Exchange requirement information

As a user, I want to be able to exchange requirements between *mantra* and other tools,
because requirements are likely stored in other requirements management tools.

### `exchange.requirement.schema`: Schema to exchange requirements information

- **Parents:** ["requirement"]

There are various requirements management tools, and it is infeasible to implement collectors for each one.
Therefore, a JSON schema must be defined to which tools can export to.

Besides JSON, the schema should also be usable for formats such as YAML, TOML, RON (Rust Object Notation),
because they are similar to JSON and might be preferred by some users.

## `exchange.annotation`: Exchange annotation information

- **Parents:** ["annotation"]

As a user, I want to be able to addretrieve annotations to/from *mantra*,
because annotations may be collected externally, or are used in other analysis tools.

### `exchange.annotation.schema`: Schema to exchange annotation information

- **Parents:** ["annotation"]

The schema must be able to represent annotation data used by *mantra*.

## `exchange.verification`: Exchange verification information

- **Parents:** ["verification"]

Verification data such as code coverage and test results is often produced and analyzed by multiple tools.
Therefore, *mantra* must allow standardized or widely-used formats as inputs besides *mantra* tailored formats.

### `exchange.verification.schema`: Provide *mantra* specific schema to exchange code coverage and test information

No standardized or widely-used format so far could be found that closely combines code coverage and test information.
Therefore, *mantra* should provide a schema that allows to add coverage data to test runs and/or test cases.

### `exchange.verification.test`: Exchange test data using standardized or widely-used formats

Standardized or widely-used formats mentioned as sub-requirements
cannot store coverage data alongside the test data.
This has the following implications:

- **Format as Input:**

  If a file adhering to a format mentioned under `exchange.verification.test` is given
  without additional coverage formats mentioned under `exchange.verification.coverage`,
  no coverage data will be available for the mentioned test suites and test cases.

- **Format as Output:**

  Only stored test data is output.
  Possibly related coverage data is ignored.

#### `exchange.verification.test.junit`: Exchange test data using the JUnit format

[JUnit XML](https://llg.cubic.org/docs/junit/) is a widely-used format for exchanging test data,
and must therefore be supported as in- and output format for test result information.

The equivalent of a verification run in *mantra* in the JUnit format is called test suite.

### `exchange.verification.coverage`: Exchange code coverage data using standardized or widely-used formats

All standardized or widely-used formats listed as sub-requirements
cannot store test data alongside the coverage data.
This has the following implications:

- **Format as Input:**

  Since *mantra* links coverage data to test data, it is not possible to add coverage data
  without providing related test data that adheres to one of the formats listed in `exchange.verification.test`.

  An error must be thrown if no test data is provided.

- **Format as Output:**

  Without restricting the output to one or more verification runs,
  the aggregated coverage over all verification runs is output.

#### `exchange.verification.coverage.cobertura`: Exchange code coverage data using the Cobertura format

[Cobertura](https://github.com/gcovr/gcovr/blob/main/tests/cobertura.coverage-04.dtd)
is a widely-used format for exchanging code coverage data.
However, there seems to be no standardized format for exchanging multiple condition coverage or mc/dc data.
Therefore, *mantra* must only be able to handle `statement`, `condition`, `branch`, and `function` coverage
when exchanging code coverage data using the Cobertura format.

## `exchange.review`: Exchange review data

- **Parents:** ["review"]

*mantra* must provide a standardized way to exchange reviews
with third party tools, because reviews may be managed
or further processed by external tools.

### `exchange.review.schema`: Provide *mantra* specific schema to exchange reviews

The review format to verify manual requirements and override verification data is fairly specific to *mantra*.
Therefore, *mantra* must provide a JSON schema that allows to exchange review data.
