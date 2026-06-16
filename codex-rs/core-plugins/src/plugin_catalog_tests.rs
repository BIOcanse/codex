use codex_plugin::AppConnectorId;
use codex_utils_absolute_path::AbsolutePathBuf;
use pretty_assertions::assert_eq;
use tempfile::tempdir;

use super::*;
use crate::loader::PluginCapabilityProjection;
use crate::test_support::write_file;
use crate::test_support::write_openai_curated_marketplace;

fn expected_capability_summary(connector_id: &str) -> PluginCapabilitySummary {
    PluginCapabilitySummary {
        config_name: "sample@openai-curated".to_string(),
        display_name: "sample".to_string(),
        description: Some(
            "Plugin that includes skills, MCP servers, and app connectors".to_string(),
        ),
        has_skills: true,
        mcp_server_names: vec!["sample-docs".to_string()],
        app_connector_ids: vec![AppConnectorId(connector_id.to_string())],
    }
}

async fn sample_capability(snapshot: PluginCatalogSnapshot) -> PluginCapabilitySummary {
    snapshot
        .capability_facts("sample@openai-curated")
        .await
        .expect("summary should load")
        .expect("sample entry should exist")
        .into_summary(PluginCapabilityProjection::SourceFacts)
}

fn revisioned_source(
    root: &AbsolutePathBuf,
    revision_path: &AbsolutePathBuf,
) -> PluginCatalogSource {
    PluginCatalogSource::filesystem_root(
        root.clone(),
        PluginCatalogLoadMode::for_revision(PluginCatalogRevision::read(revision_path.clone())),
    )
}

fn plugin_names(snapshot: PluginCatalogSnapshot) -> Vec<String> {
    snapshot
        .marketplace_outcome()
        .marketplaces
        .into_iter()
        .flat_map(|marketplace| marketplace.plugins)
        .map(|plugin| plugin.name)
        .collect()
}

#[test]
fn matching_revision_reuses_membership_and_new_revision_reloads_it() {
    let temp = tempdir().expect("tempdir");
    write_openai_curated_marketplace(temp.path(), &["sample"]);
    let revision_path = temp.path().join(".revision");
    write_file(&revision_path, "one");
    let root = AbsolutePathBuf::try_from(temp.path().to_path_buf()).expect("absolute root");
    let revision_path = AbsolutePathBuf::try_from(revision_path).expect("absolute revision path");
    let catalog = PluginCatalog::new(/*restriction_product*/ Some(Product::Codex));

    let first = catalog
        .snapshot(&[revisioned_source(&root, &revision_path)])
        .expect("first snapshot");
    assert_eq!(plugin_names(first), vec!["sample"]);

    write_openai_curated_marketplace(temp.path(), &["sample", "second"]);
    let matching_revision = catalog
        .snapshot(&[revisioned_source(&root, &revision_path)])
        .expect("matching revision snapshot");
    assert_eq!(plugin_names(matching_revision), vec!["sample"]);

    write_file(revision_path.as_path(), "two");
    let changed_revision = catalog
        .snapshot(&[revisioned_source(&root, &revision_path)])
        .expect("changed revision snapshot");
    assert_eq!(plugin_names(changed_revision), vec!["sample", "second"]);

    write_openai_curated_marketplace(temp.path(), &["sample", "second", "third"]);
    let rebuilt = catalog
        .snapshot(&[PluginCatalogSource::filesystem_root(
            root.clone(),
            PluginCatalogLoadMode::AlwaysRebuild,
        )])
        .expect("always rebuild snapshot");
    assert_eq!(plugin_names(rebuilt), vec!["sample", "second", "third"]);

    let revisioned_again = catalog
        .snapshot(&[revisioned_source(&root, &revision_path)])
        .expect("revisioned snapshot after rebuild");
    assert_eq!(
        plugin_names(revisioned_again),
        vec!["sample", "second", "third"]
    );
}

#[tokio::test]
async fn matching_revision_reuses_capabilities_and_new_revision_reloads_them() {
    let temp = tempdir().expect("tempdir");
    write_openai_curated_marketplace(temp.path(), &["sample"]);
    let app_path = temp.path().join("plugins/sample/.app.json");
    write_file(&app_path, r#"{"apps":{"sample":{"id":"connector_first"}}}"#);
    let revision_path = temp.path().join(".revision");
    write_file(&revision_path, "one");
    let root = AbsolutePathBuf::try_from(temp.path().to_path_buf()).expect("absolute root");
    let revision_path = AbsolutePathBuf::try_from(revision_path).expect("absolute revision path");
    let catalog = PluginCatalog::new(/*restriction_product*/ Some(Product::Codex));
    let revision_one = || revisioned_source(&root, &revision_path);

    let first =
        sample_capability(catalog.snapshot(&[revision_one()]).expect("first snapshot")).await;
    assert_eq!(first, expected_capability_summary("connector_first"));

    write_file(
        &app_path,
        r#"{"apps":{"sample":{"id":"connector_second"}}}"#,
    );
    let matching_revision = sample_capability(
        catalog
            .snapshot(&[revision_one()])
            .expect("matching revision snapshot"),
    )
    .await;
    assert_eq!(matching_revision, first);

    write_file(revision_path.as_path(), "two");
    let revision_two = revisioned_source(&root, &revision_path);
    let changed_revision = sample_capability(
        catalog
            .snapshot(&[revision_two])
            .expect("changed revision snapshot"),
    )
    .await;
    assert_eq!(
        changed_revision,
        expected_capability_summary("connector_second")
    );

    write_file(&app_path, r#"{"apps":{"sample":{"id":"connector_third"}}}"#);
    let rebuilt = sample_capability(
        catalog
            .snapshot(&[PluginCatalogSource::filesystem_root(
                root.clone(),
                PluginCatalogLoadMode::AlwaysRebuild,
            )])
            .expect("always rebuild snapshot"),
    )
    .await;
    assert_eq!(rebuilt, expected_capability_summary("connector_third"));

    let revisioned_again = sample_capability(
        catalog
            .snapshot(&[revisioned_source(&root, &revision_path)])
            .expect("revisioned snapshot after rebuild"),
    )
    .await;
    assert_eq!(revisioned_again, rebuilt);
}

#[tokio::test]
async fn revision_change_before_lazy_load_rejects_the_stale_snapshot() {
    let temp = tempdir().expect("tempdir");
    write_openai_curated_marketplace(temp.path(), &["sample"]);
    let app_path = temp.path().join("plugins/sample/.app.json");
    write_file(&app_path, r#"{"apps":{"sample":{"id":"connector_first"}}}"#);
    let revision_path = temp.path().join(".revision");
    write_file(&revision_path, "one");
    let root = AbsolutePathBuf::try_from(temp.path().to_path_buf()).expect("absolute root");
    let revision_path = AbsolutePathBuf::try_from(revision_path).expect("absolute revision path");
    let catalog = PluginCatalog::new(/*restriction_product*/ Some(Product::Codex));
    let stale_snapshot = catalog
        .snapshot(&[revisioned_source(&root, &revision_path)])
        .expect("initial snapshot");

    write_file(
        &app_path,
        r#"{"apps":{"sample":{"id":"connector_second"}}}"#,
    );
    write_file(revision_path.as_path(), "two");

    assert!(matches!(
        stale_snapshot
            .capability_facts("sample@openai-curated")
            .await,
        Err(PluginCatalogCapabilityError::SourceChanged)
    ));
    let current = sample_capability(
        catalog
            .snapshot(&[revisioned_source(&root, &revision_path)])
            .expect("current snapshot"),
    )
    .await;
    assert_eq!(current, expected_capability_summary("connector_second"));
}

#[tokio::test]
async fn capability_load_errors_are_retried_instead_of_cached() {
    let temp = tempdir().expect("tempdir");
    write_openai_curated_marketplace(temp.path(), &["sample"]);
    let revision_path = temp.path().join(".revision");
    write_file(&revision_path, "one");
    let root = AbsolutePathBuf::try_from(temp.path().to_path_buf()).expect("absolute root");
    let revision_path = AbsolutePathBuf::try_from(revision_path).expect("absolute revision path");
    let catalog = PluginCatalog::new(/*restriction_product*/ Some(Product::Codex));
    let snapshot = catalog
        .snapshot(&[revisioned_source(&root, &revision_path)])
        .expect("snapshot");
    let skill_path = temp.path().join("plugins/sample/skills/SKILL.md");
    write_file(&skill_path, "---\nname: invalid");

    assert!(matches!(
        snapshot.capability_facts("sample@openai-curated").await,
        Err(PluginCatalogCapabilityError::InvalidPlugin(_))
    ));

    write_file(&skill_path, "---\nname: sample\ndescription: sample\n---\n");
    let recovered = snapshot
        .capability_facts("sample@openai-curated")
        .await
        .expect("fixed capability files should be retried")
        .expect("sample entry should exist")
        .into_summary(PluginCapabilityProjection::SourceFacts);
    assert_eq!(recovered, expected_capability_summary("connector_calendar"));
}
