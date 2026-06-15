use codex_tools::JsonSchema;
use codex_tools::LIST_AVAILABLE_PLUGINS_TO_INSTALL_TOOL_NAME;
use codex_tools::REQUEST_PLUGIN_INSTALL_TOOL_NAME;
use codex_tools::REQUEST_PLUGIN_INSTALLS_TOOL_NAME;
use codex_tools::ResponsesApiTool;
use codex_tools::ToolSpec;
use serde_json::json;
use std::collections::BTreeMap;

use super::request_plugin_install::MAX_REQUEST_PLUGIN_INSTALLS_ENTRIES;

pub(crate) fn create_request_plugin_install_tool() -> ToolSpec {
    let properties = BTreeMap::from([
        (
            "tool_type".to_string(),
            JsonSchema::string(Some(
                "Type of discoverable tool to suggest. Use \"connector\" or \"plugin\"."
                    .to_string(),
            )),
        ),
        (
            "action_type".to_string(),
            JsonSchema::string(Some("Suggested action for the tool. Use \"install\".".to_string())),
        ),
        (
            "tool_id".to_string(),
            JsonSchema::string(Some("Connector or plugin id to suggest.".to_string())),
        ),
        (
            "suggest_reason".to_string(),
            JsonSchema::string(Some(
                "Concise one-line user-facing reason why this plugin or connector can help with the current request."
                    .to_string(),
            )),
        ),
    ]);
    let description = format!(
        "# Request plugin/connector install\n\nUse this tool only after `{LIST_AVAILABLE_PLUGINS_TO_INSTALL_TOOL_NAME}` returns a plugin or connector that exactly matches the user's explicit request.\n\nDo not use it for adjacent capabilities, broad recommendations, or tools that merely seem useful. Pass the returned `tool_type` through directly, and pass the returned `id` as `tool_id`.\n\nIMPORTANT: DO NOT call this tool in parallel with other tools."
    );

    ToolSpec::Function(ResponsesApiTool {
        name: REQUEST_PLUGIN_INSTALL_TOOL_NAME.to_string(),
        description,
        strict: false,
        defer_loading: None,
        parameters: JsonSchema::object(
            properties,
            Some(vec![
                "tool_type".to_string(),
                "action_type".to_string(),
                "tool_id".to_string(),
                "suggest_reason".to_string(),
            ]),
            Some(false.into()),
        ),
        output_schema: None,
    })
}

pub(crate) fn create_request_plugin_installs_tool() -> ToolSpec {
    let description = format!(
        "# Request plugin/connector install\n\nUse this tool only after `{LIST_AVAILABLE_PLUGINS_TO_INSTALL_TOOL_NAME}` returns one or more plugins or connectors that exactly match the user's explicit request.\n\nDo not use it for adjacent capabilities, broad recommendations, or tools that merely seem useful. Make one call with `entries` for a flat list or `categories` when alternatives are organized by category; use one flat `entries` item for a single target, with at most {MAX_REQUEST_PLUGIN_INSTALLS_ENTRIES} entries total. Pass only exact `tool_type` and `tool_id` values returned by `{LIST_AVAILABLE_PLUGINS_TO_INSTALL_TOOL_NAME}`; Codex resolves picker labels and metadata from that known tool list.\n\nWhen this tool returns, the user-visible install picker has resolved and is no longer visible.\n\nIMPORTANT: DO NOT call this tool in parallel with other tools."
    );

    ToolSpec::Function(ResponsesApiTool {
        name: REQUEST_PLUGIN_INSTALLS_TOOL_NAME.to_string(),
        description,
        strict: false,
        defer_loading: None,
        parameters: JsonSchema::one_of(
            vec![flat_picker_schema(), categorized_picker_schema()],
            Some(
                "Use the flat picker shape for one or more exact targets, or the categorized picker shape for grouped exact install candidates."
                    .to_string(),
            ),
        ),
        output_schema: None,
    })
}

pub(crate) fn create_request_plugin_installs_tool_for_tui() -> ToolSpec {
    let description = format!(
        "# Request plugin/connector install\n\nUse this tool only after `{LIST_AVAILABLE_PLUGINS_TO_INSTALL_TOOL_NAME}` returns a connector that exactly matches the user's explicit request.\n\nDo not use it for adjacent capabilities, broad recommendations, or tools that merely seem useful. Make one call with exactly one `entries` item. Pass only exact `tool_type` and `tool_id` values returned by `{LIST_AVAILABLE_PLUGINS_TO_INSTALL_TOOL_NAME}`; Codex resolves picker labels and metadata from that known tool list.\n\nWhen this tool returns, the user-visible install picker has resolved and is no longer visible.\n\nIMPORTANT: DO NOT call this tool in parallel with other tools."
    );

    ToolSpec::Function(ResponsesApiTool {
        name: REQUEST_PLUGIN_INSTALLS_TOOL_NAME.to_string(),
        description,
        strict: false,
        defer_loading: None,
        parameters: single_entry_picker_schema(),
        output_schema: None,
    })
}

fn flat_picker_schema() -> JsonSchema {
    JsonSchema::object(
        BTreeMap::from([
            ("action_type".to_string(), install_action_schema()),
            (
                "entries".to_string(),
                JsonSchema::array(
                    picker_entry_schema(),
                    Some("Flat list of exact install candidates.".to_string()),
                ),
            ),
        ]),
        Some(vec!["action_type".to_string(), "entries".to_string()]),
        Some(false.into()),
    )
}

fn single_entry_picker_schema() -> JsonSchema {
    JsonSchema::object(
        BTreeMap::from([
            ("action_type".to_string(), install_action_schema()),
            (
                "entries".to_string(),
                JsonSchema::array(
                    connector_picker_entry_schema(),
                    Some("Exactly one connector install candidate.".to_string()),
                ),
            ),
        ]),
        Some(vec!["action_type".to_string(), "entries".to_string()]),
        Some(false.into()),
    )
}

fn connector_picker_entry_schema() -> JsonSchema {
    JsonSchema::object(
        BTreeMap::from([
            (
                "tool_id".to_string(),
                JsonSchema::string(Some(
                    "Exact connector id returned by list_available_plugins_to_install.".to_string(),
                )),
            ),
            (
                "tool_type".to_string(),
                JsonSchema::string_enum(
                    vec![json!("connector")],
                    Some(
                        "Use the connector type returned by list_available_plugins_to_install."
                            .to_string(),
                    ),
                ),
            ),
        ]),
        Some(vec!["tool_id".to_string(), "tool_type".to_string()]),
        Some(false.into()),
    )
}

fn categorized_picker_schema() -> JsonSchema {
    JsonSchema::object(
        BTreeMap::from([
            ("action_type".to_string(), install_action_schema()),
            (
                "categories".to_string(),
                JsonSchema::array(
                    picker_category_schema(),
                    Some("Grouped exact install candidates.".to_string()),
                ),
            ),
        ]),
        Some(vec!["action_type".to_string(), "categories".to_string()]),
        Some(false.into()),
    )
}

fn picker_entry_schema() -> JsonSchema {
    JsonSchema::object(
        BTreeMap::from([
            (
                "tool_id".to_string(),
                JsonSchema::string(Some(
                    "Exact connector or plugin id returned by list_available_plugins_to_install."
                        .to_string(),
                )),
            ),
            (
                "tool_type".to_string(),
                tool_type_schema("Type returned by list_available_plugins_to_install.".to_string()),
            ),
        ]),
        Some(vec!["tool_id".to_string(), "tool_type".to_string()]),
        Some(false.into()),
    )
}

fn picker_category_schema() -> JsonSchema {
    JsonSchema::object(
        BTreeMap::from([
            (
                "title".to_string(),
                JsonSchema::string(Some("User-facing category title.".to_string())),
            ),
            (
                "entries".to_string(),
                JsonSchema::array(
                    picker_entry_schema(),
                    Some("Install candidates in this category.".to_string()),
                ),
            ),
        ]),
        Some(vec!["title".to_string(), "entries".to_string()]),
        Some(false.into()),
    )
}

fn tool_type_schema(description: String) -> JsonSchema {
    JsonSchema::string_enum(vec![json!("connector"), json!("plugin")], Some(description))
}

fn install_action_schema() -> JsonSchema {
    JsonSchema::string_enum(
        vec![json!("install")],
        Some("Suggested action for the tool. Use \"install\".".to_string()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use codex_tools::JsonSchema;
    use pretty_assertions::assert_eq;

    #[test]
    fn create_request_plugin_installs_tool_uses_expected_wire_shape() {
        let expected_description = concat!(
            "# Request plugin/connector install\n\n",
            "Use this tool only after `list_available_plugins_to_install` returns one or more plugins or connectors that exactly match the user's explicit request.\n\n",
            "Do not use it for adjacent capabilities, broad recommendations, or tools that merely seem useful. Make one call with `entries` for a flat list or `categories` when alternatives are organized by category; use one flat `entries` item for a single target, with at most 16 entries total. Pass only exact `tool_type` and `tool_id` values returned by `list_available_plugins_to_install`; Codex resolves picker labels and metadata from that known tool list.\n\n",
            "When this tool returns, the user-visible install picker has resolved and is no longer visible.\n\n",
            "IMPORTANT: DO NOT call this tool in parallel with other tools.",
        );

        assert_eq!(
            create_request_plugin_installs_tool(),
            ToolSpec::Function(ResponsesApiTool {
                name: "request_plugin_installs".to_string(),
                description: expected_description.to_string(),
                strict: false,
                defer_loading: None,
                parameters: JsonSchema::one_of(
                    vec![flat_picker_schema(), categorized_picker_schema()],
                    Some(
                        "Use the flat picker shape for one or more exact targets, or the categorized picker shape for grouped exact install candidates."
                            .to_string(),
                    ),
                ),
                output_schema: None,
            })
        );
    }

    #[test]
    fn create_request_plugin_installs_tool_for_tui_uses_single_entry_shape() {
        let expected_description = concat!(
            "# Request plugin/connector install\n\n",
            "Use this tool only after `list_available_plugins_to_install` returns a connector that exactly matches the user's explicit request.\n\n",
            "Do not use it for adjacent capabilities, broad recommendations, or tools that merely seem useful. Make one call with exactly one `entries` item. Pass only exact `tool_type` and `tool_id` values returned by `list_available_plugins_to_install`; Codex resolves picker labels and metadata from that known tool list.\n\n",
            "When this tool returns, the user-visible install picker has resolved and is no longer visible.\n\n",
            "IMPORTANT: DO NOT call this tool in parallel with other tools.",
        );

        assert_eq!(
            create_request_plugin_installs_tool_for_tui(),
            ToolSpec::Function(ResponsesApiTool {
                name: "request_plugin_installs".to_string(),
                description: expected_description.to_string(),
                strict: false,
                defer_loading: None,
                parameters: single_entry_picker_schema(),
                output_schema: None,
            })
        );
    }

    #[test]
    fn create_request_plugin_install_tool_preserves_legacy_wire_shape() {
        let expected_description = concat!(
            "# Request plugin/connector install\n\n",
            "Use this tool only after `list_available_plugins_to_install` returns a plugin or connector that exactly matches the user's explicit request.\n\n",
            "Do not use it for adjacent capabilities, broad recommendations, or tools that merely seem useful. Pass the returned `tool_type` through directly, and pass the returned `id` as `tool_id`.\n\n",
            "IMPORTANT: DO NOT call this tool in parallel with other tools.",
        );

        assert_eq!(
            create_request_plugin_install_tool(),
            ToolSpec::Function(ResponsesApiTool {
                name: "request_plugin_install".to_string(),
                description: expected_description.to_string(),
                strict: false,
                defer_loading: None,
                parameters: JsonSchema::object(BTreeMap::from([
                    (
                        "action_type".to_string(),
                        JsonSchema::string(Some(
                            "Suggested action for the tool. Use \"install\".".to_string(),
                        )),
                    ),
                    (
                        "suggest_reason".to_string(),
                        JsonSchema::string(Some(
                            "Concise one-line user-facing reason why this plugin or connector can help with the current request."
                                .to_string(),
                        )),
                    ),
                    (
                        "tool_id".to_string(),
                        JsonSchema::string(Some("Connector or plugin id to suggest.".to_string())),
                    ),
                    (
                        "tool_type".to_string(),
                        JsonSchema::string(Some(
                            "Type of discoverable tool to suggest. Use \"connector\" or \"plugin\"."
                                .to_string(),
                        )),
                    ),
                ]), Some(vec![
                    "tool_type".to_string(),
                    "action_type".to_string(),
                    "tool_id".to_string(),
                    "suggest_reason".to_string(),
                ]), Some(false.into())),
                output_schema: None,
            })
        );
    }
}
