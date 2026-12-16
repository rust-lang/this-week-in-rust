use clap::Parser;
use jiff::civil::Date;
use log::{error, info, warn};
use std::fs;
use twir_events::{
    args::{Args, Command},
    collect,
    edit::{TextEdit, apply_edits, replace_file},
    events::EventsByRegion,
    linter::{EventLinter, LintError},
    reader::EventsSection,
};

fn lint_document(
    content: &str,
    error_limit: u16,
    plan_fixes: bool,
) -> anyhow::Result<(EventLinter, Result<(), LintError>)> {
    let events_section = EventsSection::find(content)?;
    let mut linter = EventLinter::new(error_limit);
    let result = if plan_fixes {
        linter.lint_for_fixes(events_section.reader())
    } else {
        linter.lint(events_section.reader())
    };
    Ok((linter, result))
}

fn log_diagnostics(linter: &EventLinter) {
    for diagnostic in linter.diagnostics() {
        error!("{diagnostic}");
    }
}

fn update_document(
    original: &str,
    error_limit: u16,
    collect_events: impl FnOnce(Date, Date) -> anyhow::Result<Option<EventsByRegion>>,
) -> anyhow::Result<String> {
    let (original_linter, original_result) = lint_document(original, error_limit, true)?;
    if let Err(error) = &original_result
        && !matches!(error, LintError::ValidationFailed)
    {
        log_diagnostics(&original_linter);
        anyhow::bail!("no changes written: {error}");
    }

    let edits = original_linter.safe_edits(original)?;
    let mut updated = apply_edits(original, &edits)?;
    let (fixed_linter, fixed_result) = lint_document(&updated, error_limit, true)?;
    if fixed_linter.has_structural_errors()
        || matches!(&fixed_result, Err(error) if !matches!(error, LintError::ValidationFailed))
    {
        log_diagnostics(&original_linter);
        anyhow::bail!(
            "cannot safely update a structurally invalid document; no changes written. Diagnostics refer to the original file"
        );
    }

    let (range_start, range_end) = fixed_linter
        .newsletter_range()
        .ok_or_else(|| anyhow::anyhow!("newsletter date range unavailable"))?;
    if let Some(incoming) = collect_events(range_start, range_end)? {
        let (incoming, dropped) = incoming.partition_by_date_range(range_start, range_end);
        for (region, event) in dropped {
            let names = event
                .events()
                .iter()
                .map(|event| event.name())
                .collect::<Vec<_>>()
                .join(", ");
            warn!(
                "dropping out-of-range incoming event '{names}' in {region}: {}",
                event.overview()
            );
        }

        let merged = fixed_linter.events().merge(&incoming);
        let listings_span = fixed_linter
            .event_listings_span()
            .ok_or_else(|| anyhow::anyhow!("event listing source span unavailable"))?;
        updated = apply_edits(
            &updated,
            &[TextEdit::new(listings_span, merged.to_string())],
        )?;
    }

    let (final_linter, final_result) = lint_document(&updated, error_limit, false)?;
    if let Err(error) = final_result {
        if original_result.is_err() {
            error!("update failed; no changes written. Diagnostics refer to the original file");
            log_diagnostics(&original_linter);
        } else {
            error!(
                "update failed; no changes written. Diagnostics refer to the in-memory candidate, not the original file"
            );
            log_diagnostics(&final_linter);
        }
        anyhow::bail!("updated document is invalid: {error}");
    }

    if !edits.is_empty() {
        info!("prepared {} safe edit(s)", edits.len());
    }
    Ok(updated)
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let log_level = if args.debug {
        log::Level::Debug
    } else {
        log::Level::Info
    };
    simple_logger::init_with_level(log_level).expect("failed to init logger");

    match args.command {
        Command::Lint(draft) => {
            info!("reading file '{}'", draft.draft.display());
            let content = fs::read_to_string(&draft.draft)?;
            let (linter, result) = lint_document(&content, args.error_limit, false)?;
            log_diagnostics(&linter);
            result?;
        }
        Command::Update {
            draft,
            event_sources,
        } => {
            info!("reading file '{}'", draft.draft.display());
            let original = fs::read_to_string(&draft.draft)?;
            let updated = update_document(&original, args.error_limit, |start, end| {
                let Some(sources_path) = event_sources else {
                    return Ok(None);
                };
                info!("collecting events using '{}'", sources_path.display());
                let collection = collect::collect(&sources_path, start, end)?;
                for warning in collection.warnings {
                    warn!("{warning}");
                }
                Ok(Some(collection.events))
            })?;
            if updated != original {
                replace_file(&draft.draft, &updated)?;
                info!("updated '{}'", draft.draft.display());
            }
        }
    }

    info!("lgtm!");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use twir_events::events::CollectedEventsByRegion;

    fn fixture(name: &str) -> String {
        fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures")
                .join(name),
        )
        .unwrap()
    }

    fn incoming(name: &str) -> EventsByRegion {
        let collected: CollectedEventsByRegion = serde_json::from_str(&fixture(name)).unwrap();
        EventsByRegion::try_from(collected).unwrap()
    }

    #[test]
    fn update_merges_events_into_existing_or_empty_listings() {
        for draft in ["valid.md", "no-events.md"] {
            let updated = update_document(&fixture(draft), 20, |_, _| {
                Ok(Some(incoming("events.json")))
            })
            .unwrap();
            assert_eq!(updated, fixture("expected-updated.md"));
        }
    }

    #[test]
    fn update_preserves_all_links_in_an_existing_event_listing() {
        let updated = update_document(&fixture("fixable-ordering.md"), 20, |_, _| {
            Ok(Some(incoming("events.json")))
        })
        .unwrap();

        assert!(updated.contains("[**New European Event**](https://example.com/events/2/)"));
        assert!(updated.contains("[**Earlier Event**](https://example.com/events/earlier/)"));
        assert!(
            updated.contains("[**Workshop**](https://example.com/events/workshop/)"),
            "merging collected events dropped the second link from the existing listing"
        );
    }

    #[test]
    fn update_drops_out_of_range_incoming_events() {
        let updated = update_document(&fixture("valid.md"), 20, |_, _| {
            Ok(Some(incoming("out-of-range-events.json")))
        })
        .unwrap();
        assert!(!updated.contains("Old Incoming Event"));
        assert!(updated.contains("Test Event"));
        assert!(lint_document(&updated, 20, false).unwrap().1.is_ok());
    }

    #[test]
    fn update_rejects_an_invalid_merged_document() {
        let result = update_document(&fixture("valid.md"), 20, |_, _| {
            Ok(Some(incoming("unrenderable-events.json")))
        });
        assert!(
            result
                .unwrap_err()
                .to_string()
                .contains("updated document is invalid")
        );
    }

    #[test]
    fn merge_can_resolve_errors_left_after_safe_fixes() {
        // The duplicate remains after removing the old event, but merging deduplicates it.
        let updated = update_document(&fixture("partially-fixable.md"), 20, |_, _| {
            Ok(Some(EventsByRegion::new()))
        })
        .unwrap();
        assert!(!updated.contains("Old Event"));
        assert_eq!(updated.matches("**Duplicate Event**").count(), 1);
        assert!(lint_document(&updated, 20, false).unwrap().1.is_ok());
    }

    #[test]
    fn update_does_not_merge_away_malformed_source_even_after_diagnostic_limit() {
        let original = fixture("partially-fixable.md")
            .replace("* 2024-10-25", "malformed event\n* 2024-10-25");
        let result = update_document(&original, 1, |_, _| {
            panic!("must not collect or merge a structurally invalid document")
        });
        assert!(
            result
                .unwrap_err()
                .to_string()
                .contains("structurally invalid")
        );
    }
}
