use std::collections::HashMap;

use mantra_schema::{
    Line,
    report::tests::{CoverageSummary, ResolvedCoverageState, TestCoverageSummary},
};

use crate::{cmd::report::db::schemas::test_runs::ResolvedLineCoverage, db::MantraTransaction};

pub(crate) async fn generate_overall_test_coverage<'db>(
    transaction: &mut MantraTransaction<'db>,
) -> Result<TestCoverageSummary, anyhow::Error> {
    let uncovered_state = ResolvedCoverageState::Uncovered.as_number();
    let covered_state = ResolvedCoverageState::Covered.as_number();
    let excluded_state = ResolvedCoverageState::Excluded.as_number();
    let unknown_state = ResolvedCoverageState::Unknown.as_number();

    // resolve lines across products
    let resolved_lines: Vec<_> = sqlx::query!(
        r#"
        select
            cov_filepath,
            cov_line,
            case
                -- covered
                when count(*) filter (where cov_state = $1) > 0 then $1
                -- excluded
                when count(*) filter (where cov_state = $2) > 0 then $2
                -- uncovered
                when count(*) filter (where cov_state = $3) > 0 then $3
                -- anything else is unknown
                else $4
            end as "cov_state!:i64"
        from ResolvedLineCoverageStates
        group by cov_filepath, cov_line
        "#,
        covered_state,
        excluded_state,
        uncovered_state,
        unknown_state,
    )
    .fetch_all(transaction.as_mut())
    .await?
    .into_iter()
    .map(|l| ResolvedLineCoverage {
        filepath: l.cov_filepath,
        line: l.cov_line,
        state: l
            .cov_state
            .try_into()
            .expect("Valid line state in database"),
    })
    .collect();

    let mut resolved_files = HashMap::<String, HashMap<Line, ResolvedLineCoverage>>::new();

    for resolved_line in resolved_lines {
        let entry = resolved_files
            .entry(resolved_line.filepath.clone())
            .or_default();
        entry
            .entry(resolved_line.line)
            .and_modify(|_| {
                log::warn!(
                    "Multiple resolved line coverage entries for line '{}' in file '{}'",
                    resolved_line.line,
                    resolved_line.filepath
                )
            })
            .or_insert(resolved_line);
    }

    let coverable_lines_record = sqlx::query!(
        r#"
        select sum(coverable_lines) as "coverable_lines!:i64"
        from CoverableLinesPerFilepath
        "#,
    )
    .fetch_one(transaction.as_mut())
    .await?;

    let mut test_summary = TestCoverageSummary {
        lines: CoverageSummary {
            total: coverable_lines_record.coverable_lines,
            ..Default::default()
        },
    };

    for (_filepath, lines_map) in resolved_files {
        // intentionally left "total = 0", because the total number of coverable lines
        // is taken from CoverableLinesPerFilepath
        //
        // Otherwise, `add()` below would wrongfully increase the total count.
        let mut lines_summary = CoverageSummary::default();

        for line in lines_map.into_values() {
            match line.state {
                ResolvedCoverageState::Covered => lines_summary.covered.cnt += 1,
                ResolvedCoverageState::Excluded => lines_summary.excluded.cnt += 1,
                ResolvedCoverageState::Uncovered => lines_summary.uncovered.cnt += 1,
                ResolvedCoverageState::Unknown => lines_summary.unknown.cnt += 1,
                ResolvedCoverageState::OverriddenCovered => {
                    lines_summary.overridden_covered.cnt += 1
                }
                ResolvedCoverageState::OverriddenUncovered => {
                    lines_summary.overridden_uncovered.cnt += 1
                }
                ResolvedCoverageState::OverriddenExcluded => {
                    lines_summary.overridden_excluded.cnt += 1
                }
            }
        }

        test_summary.lines.add(&lines_summary);
    }

    // not every coverable line may have been reported by the test.
    // we treat those lines as "unknown"
    test_summary.lines.unknown.cnt += test_summary.lines.total
        - (test_summary.lines.covered.cnt
            + test_summary.lines.excluded.cnt
            + test_summary.lines.uncovered.cnt
            + test_summary.lines.unknown.cnt
            + test_summary.lines.overridden_covered.cnt
            + test_summary.lines.overridden_uncovered.cnt
            + test_summary.lines.overridden_excluded.cnt);

    test_summary.lines.update_percentages();

    Ok(test_summary)
}
