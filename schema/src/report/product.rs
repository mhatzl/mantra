use jiff::ZonedDateTime;

use crate::{
    Properties,
    product::ProductId,
    report::{
        formattable_content::FormattableContent,
        requirement::RequirementReference,
        requirements::RequirementsSummary,
        review::ReviewReference,
        reviews::ReviewsSummary,
        test_run::TestRunReference,
        tests::{TestCoverageSummary, TestsSummary},
    },
};

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub struct ProductReportSchema {
    /// The schema version.
    /// [req("exchange.versioned")]
    #[serde(serialize_with = "crate::serialize_schema_version")]
    pub schema_version: Option<String>,
    /// The datetime the product was last collected.
    ///
    /// **Note:** The date must be given adhering to the Temporal ISO 8601 grammar.
    /// See: https://tc39.es/proposal-temporal/#sec-temporal-iso8601grammar
    #[schemars(with = "String")]
    pub last_collected_date: ZonedDateTime,
    pub summary: ProductSummary,
    pub root_requirements: Vec<RequirementReference>,
    pub root_test_runs: Vec<TestRunReference>,
    pub reviews: Vec<ReviewReference>,
    /// The product ID.
    ///
    /// TODO: map to requirement
    pub id: ProductId,
    /// The name of the product.
    ///
    /// TODO: map to requirement
    pub name: String,
    /// Optional baseline of the product.
    /// e.g. git branch or commit hash
    ///
    /// TODO: map to requirement
    pub base: Option<String>,
    /// Optional version of the product.
    ///
    /// TODO: map to requirement
    pub version: Option<String>,
    /// Optional link to the homepage of the product.
    ///
    /// TODO: map to requirement
    pub homepage: Option<String>,
    /// Optional link to the repository of the product.
    ///
    /// TODO: map to requirement
    pub repository: Option<String>,
    /// Optional license of the product.
    ///
    /// TODO: map to requirement
    pub license: Option<String>,
    /// Optional description of the product.
    ///
    /// TODO: map to requirement
    pub description: Option<FormattableContent>,
    /// Optional properties of the product.
    ///
    /// TODO: map to requirement
    pub properties: Option<Properties>,
}

impl ProductReportSchema {
    pub fn metadata(&self) -> ProductMetadata {
        ProductMetadata {
            id: self.id.clone(),
            name: self.name.clone(),
            base: self.base.clone(),
            version: self.version.clone(),
            homepage: self.homepage.clone(),
            repository: self.repository.clone(),
            license: self.license.clone(),
        }
    }
}

#[derive(
    Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub struct ProductSummary {
    pub requirements: RequirementsSummary,
    pub test_cases: TestsSummary,
    pub reviews: ReviewsSummary,
    pub coverage: TestCoverageSummary,
}

// Note: Intentionally left out `add_coverage()`, because coverage spans across products and tests.
// It must therefore be newly queried for each level.
impl ProductSummary {
    pub fn new(coverage: TestCoverageSummary) -> Self {
        Self {
            coverage,
            ..Default::default()
        }
    }

    pub fn add_requirements(&mut self, requirements: &RequirementsSummary) {
        self.requirements.add(requirements);
    }

    pub fn add_test_cases(&mut self, test_cases: &TestsSummary) {
        self.test_cases.add(test_cases);
    }

    pub fn add_reviews(&mut self, reviews: &ReviewsSummary) {
        self.reviews.add(reviews);
    }
}

#[derive(
    Debug, Clone, Hash, PartialEq, Eq, serde::Serialize, serde::Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub struct ProductMetadata {
    /// The product ID.
    ///
    /// TODO: map to requirement
    pub id: ProductId,
    /// The name of the product.
    ///
    /// TODO: map to requirement
    pub name: String,
    /// Optional baseline of the product.
    /// e.g. git branch or commit hash
    ///
    /// TODO: map to requirement
    pub base: Option<String>,
    /// Optional version of the product.
    ///
    /// TODO: map to requirement
    pub version: Option<String>,
    /// Optional link to the homepage of the product.
    ///
    /// TODO: map to requirement
    pub homepage: Option<String>,
    /// Optional link to the repository of the product.
    ///
    /// TODO: map to requirement
    pub repository: Option<String>,
    /// Optional license of the product.
    ///
    /// TODO: map to requirement
    pub license: Option<String>,
}
