use jiff::{SignedDuration, ZonedDateTime};
use relative_path::RelativePathBuf;

use crate::{
    Origin, Properties, TEST_RUNS_FOLDER_NAME,
    encoding::TargetEncoding,
    product::ProductId,
    report::{
        ResolvedRevision,
        formattable_content::FormattableContent,
        product::ProductMetadata,
        review::ReviewReference,
        test_case::TestCaseReference,
        tests::{TestCoverage, TestRelatedRequirement, TestState, TestsSummary},
    },
    test_runs::LogOutput,
};

#[derive(
    Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub struct TestRunReference {
    pub product_id: ProductId,
    pub name: String,
    pub state: TestState,
}

impl TestRunReference {
    pub fn url_path(&self) -> RelativePathBuf {
        self.encode_path(TargetEncoding::Url)
    }

    pub fn os_path(&self) -> RelativePathBuf {
        self.encode_path(TargetEncoding::Os)
    }

    fn encode_path(&self, target: TargetEncoding) -> RelativePathBuf {
        let product_path = match target {
            TargetEncoding::Os => self.product_id.os_path(),
            TargetEncoding::Url => self.product_id.url_path(),
        };

        let limit_name = crate::encoding::limit_str_len(&self.name);
        let encoded_ref = crate::encoding::encode(&limit_name, target);

        product_path.join(TEST_RUNS_FOLDER_NAME).join(encoded_ref)
    }
}

/// Represents a test run in *mantra*.
/// [req("testcov.test_run")]
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub struct TestRunReportSchema {
    /// The schema version.
    /// [req("exchange.versioned")]
    #[serde(serialize_with = "crate::serialize_schema_version")]
    pub schema_version: Option<String>,
    pub product: ProductMetadata,
    /// The name of the test run.
    /// [req("testcov.test_run.id")]
    pub name: String,
    /// The UTC date the test run execution started.
    ///
    /// **Note:** The date must be given adhering to the Temporal ISO 8601 grammar.
    /// See: https://tc39.es/proposal-temporal/#sec-temporal-iso8601grammar
    ///
    /// [req("testcov.test_run.date")]
    #[schemars(with = "String")]
    pub utc_date: ZonedDateTime,
    pub state: TestState,
    /// Optional description of the test run.
    pub description: Option<FormattableContent>,
    /// Optional revisions for the test run.
    pub revisions: Option<Vec<ResolvedRevision>>,
    /// Optional origin of the test run.
    /// [req("testcov.test_run.origin")]
    pub origin: Option<Origin>,
    pub schema_origin: Option<Origin>,
    /// Origins of the collect configs that collected the schema of this test run.
    pub config_origins: Option<Vec<Origin>>,
    /// Optional field to store custom information per test run.
    /// [req("testcov.test_run.metadata")]
    pub properties: Option<Properties>,
    pub schema_properties: Option<Properties>,
    /// Properties of the collect configs that collected the schema of this test run.
    pub config_properties: Option<Vec<Properties>>,
    /// Optional duration about how long the test run took.
    /// Will be displayed in seconds with nanosecond precision in decimal form.
    #[schemars(with = "Option<f64>")]
    #[serde(with = "crate::test_runs::duration_as_saturating_seconds_f64", default)]
    pub duration_sec: Option<SignedDuration>,
    /// Optional logs that were output during the execution of the test run.
    ///
    // TODO: add req
    pub logs: Option<Vec<LogOutput>>,
    /// Overview of test cases that are part of the test run.
    /// [req("testcov.test_case")]
    pub test_cases: Option<TestCasesOverview>,
    /// Optional test run children.
    pub child_test_runs: Option<Vec<TestRunReference>>,
    /// Optional test run parents.
    pub parent_test_runs: Option<Vec<TestRunReference>>,
    /// Optional list of coverage information per file that was collected during the test run.
    /// [req("testcov.cov")]
    pub coverage: Option<TestCoverage>,
    pub related_reqs: Option<Vec<TestRelatedRequirement>>,
    pub overridden_by: Option<Vec<ReviewReference>>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
pub struct TestCasesOverview {
    pub summary: TestsSummary,
    pub passed: Vec<TestCaseReference>,
    pub failed: Vec<TestCaseReference>,
    pub skipped: Vec<TestCaseReference>,
    pub unknown: Vec<TestCaseReference>,
    pub obsolete: Vec<TestCaseReference>,
}
