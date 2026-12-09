//! The AI configuration page: registered ACP agents and direct models, manual registration, and
//! the pre-commit check settings.
use rune::tok::TextStyle;
use rune::{El, ScrollSpec, col, row, text};
use rune_kit::{Kit, SelectOption, TextInput};

use super::Ui;
use super::model::{AppState, Registration};
use super::widgets::*;

pub fn view(ui: &Ui, k: &Kit, layer: &mut Vec<El>) -> El {
    let t = Tones::new(k);
    let busy = ui.busy;
    let loading = ui.projects_loading;
    let mut rows: Vec<El> = Vec::new();
    for agent in ui.acp_agents.clone() {
        let selected = ui.selected_model.is_empty() && ui.selected_acp == agent.name;
        let select_name = agent.name.clone();
        let remove_name = agent.name.clone();
        rows.push(
            row()
                .key(format!("acp-agent-{}", agent.name))
                .w_full()
                .padding(8.0)
                .gap(8.0)
                .items_center()
                .radius(k.radius.sm)
                .fill(t.raised)
                .child(
                    col()
                        .key("summary")
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(2.0)
                        .child(strong(k, agent.name.clone()))
                        .child(small(k, AppState::acp_agent_command(&agent))),
                )
                .child(flat_button(
                    k,
                    format!("acp-select-{}", agent.name),
                    if selected { "Selected" } else { "Select" },
                    (ui.selected_model.is_empty() || ui.selected_acp != agent.name) && !busy,
                    move |ui: &mut Ui| ui.acp_select_change(&select_name),
                ))
                .child(flat_button(
                    k,
                    format!("acp-remove-{}", agent.name),
                    "Remove",
                    ui.acp_agents.len() > 1 && !busy,
                    move |ui: &mut Ui| ui.acp_remove_agent(&remove_name),
                )),
        );
    }
    for model in ui.direct_models.clone() {
        let name = model.name.clone();
        rows.push(
            row()
                .key(format!("direct-model-{}", model.name))
                .w_full()
                .padding(8.0)
                .gap(8.0)
                .items_center()
                .radius(k.radius.sm)
                .fill(t.raised)
                .child(
                    col()
                        .key("summary")
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(2.0)
                        .child(strong(k, format!("模型 · {}", model.name)))
                        .child(small(k, format!("{} · {}", model.model, model.base_url)))
                        .child(small(
                            k,
                            if model.has_api_key {
                                "API Key 已保存"
                            } else {
                                "未设置 API Key"
                            },
                        )),
                )
                .child(flat_button(
                    k,
                    format!("model-select-{}", model.name),
                    if ui.selected_model == model.name {
                        "Selected"
                    } else {
                        "Select"
                    },
                    ui.selected_model != model.name,
                    {
                        let name = name.clone();
                        move |ui: &mut Ui| ui.model_choose(&name)
                    },
                ))
                .child(flat_button(
                    k,
                    format!("model-edit-{}", model.name),
                    "编辑",
                    true,
                    {
                        let name = name.clone();
                        move |ui: &mut Ui| ui.model_edit(&name)
                    },
                ))
                .child(flat_button(
                    k,
                    format!("model-remove-{}", model.name),
                    "Remove",
                    true,
                    move |ui: &mut Ui| ui.model_remove(&name),
                )),
        );
    }
    let fields: Vec<El> = if ui.registration_type == Registration::Model {
        vec![
            select(
                k,
                layer,
                "model-protocol",
                "模型协议",
                vec![
                    SelectOption::new("openai_chat", "OpenAI Chat Completions"),
                    SelectOption::new("openai_responses", "OpenAI Responses"),
                    SelectOption::new("anthropic", "Anthropic Messages"),
                ],
                Some(match ui.model_protocol {
                    alloy::llm::Protocol::OpenaiChat => "openai_chat",
                    alloy::llm::Protocol::OpenaiResponses => "openai_responses",
                    alloy::llm::Protocol::Anthropic => "anthropic",
                }),
                ui.model_protocol_open,
                280.0,
                !busy,
                |ui: &mut Ui| {
                    let open = !ui.model_protocol_open;
                    ui.model_protocol_open_changed(open);
                },
                |ui: &mut Ui| ui.model_protocol_open_changed(false),
                |ui: &mut Ui, value: &str, _| {
                    ui.model_protocol_change(match value {
                        "openai_responses" => alloy::llm::Protocol::OpenaiResponses,
                        "anthropic" => alloy::llm::Protocol::Anthropic,
                        _ => alloy::llm::Protocol::OpenaiChat,
                    })
                },
            ),
            TextInput::new(&ui.model_base_url)
                .label("Base URL")
                .placeholder("https://api.example.com/v1")
                .width(None)
                .disabled(busy)
                .on_edit(|ui: &mut Ui| &mut ui.model_base_url)
                .build(k)
                .key("model-base-url"),
            TextInput::new(&ui.model_id)
                .label("模型名")
                .placeholder("服务商提供的模型 ID")
                .width(None)
                .disabled(busy)
                .on_edit(|ui: &mut Ui| &mut ui.model_id)
                .build(k)
                .key("model-id"),
            TextInput::new(&ui.model_api_key)
                .label("API Key（可选）")
                .placeholder("新建可留空；更新时留空保留已有密钥")
                .width(None)
                .disabled(busy)
                .on_edit(|ui: &mut Ui| &mut ui.model_api_key)
                .build(k)
                .key("model-api-key"),
            small(
                k,
                "选择服务支持的协议。Base URL 可填服务根地址、/v1 地址或对应协议的完整接口地址。",
            ),
        ]
    } else {
        vec![
            TextInput::new(&ui.acp_new_command)
                .label("命令字符串")
                .placeholder("opencode acp")
                .width(None)
                .disabled(busy)
                .on_edit(|ui: &mut Ui| &mut ui.acp_new_command)
                .on_submit(|ui: &mut Ui, _| ui.acp_add_agent())
                .build(k)
                .key("acp-agent-command"),
            small(k, "命令支持参数及引号，例如 opencode acp。"),
        ]
    };
    let register = if ui.registration_type == Registration::Model {
        button(
            k,
            "model-register",
            if busy {
                "保存中…"
            } else {
                "注册 / 更新"
            },
            !busy && !loading,
            |ui: &mut Ui| ui.model_register(),
        )
    } else {
        button(
            k,
            "acp-add-agent",
            if busy {
                "保存中…"
            } else {
                "注册 / 更新"
            },
            !busy && !loading,
            |ui: &mut Ui| ui.acp_add_agent(),
        )
    };
    col()
        .key("settings-page")
        .w_full()
        .h_full()
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .padding(28.0)
        .gap(12.0)
        .fill(t.bg)
        .child(
            row()
                .key("settings-head")
                .gap(12.0)
                .items_center()
                .child(flat_button(
                    k,
                    "acp-back",
                    "← Back",
                    true,
                    |ui: &mut Ui| ui.acp_page_close(),
                ))
                .child(
                    text("AI configuration")
                        .font(TextStyle::new(18.0, 700.0))
                        .color(t.text),
                ),
        )
        .child(small(
            k,
            "选择 ACP 代理或直连模型，用于生成并提交 Commit message。",
        ))
        .child(small(
            k,
            if ui.acp_agents.is_empty() && loading {
                "Loading saved ACP agents…"
            } else {
                "已注册的 ACP 代理和直连模型"
            },
        ))
        .child(col().key("provider-rows").w_full().gap(4.0).children(rows))
        .child(small(k, "手动注册"))
        .child(
            row()
                .key("registration-type")
                .gap(8.0)
                .child(selected_flat_button(
                    k,
                    "register-acp",
                    "ACP 代理",
                    ui.registration_type != Registration::Acp,
                    true,
                    |ui: &mut Ui| ui.registration_type_change(Registration::Acp),
                ))
                .child(selected_flat_button(
                    k,
                    "register-model",
                    "直连模型",
                    ui.registration_type != Registration::Model,
                    true,
                    |ui: &mut Ui| ui.registration_type_change(Registration::Model),
                )),
        )
        .child(
            TextInput::new(&ui.acp_new_name)
                .label("名称")
                .placeholder("e.g. Xiaoli work")
                .width(None)
                .disabled(busy)
                .on_edit(|ui: &mut Ui| &mut ui.acp_new_name)
                .build(k)
                .key("acp-agent-name"),
        )
        .child(
            col()
                .key("registration-fields")
                .w_full()
                .gap(12.0)
                .children(fields),
        )
        .child(row().key("register-row").gap(8.0).child(register))
        .child(
            text(ui.acp_message.clone())
                .key("acp-settings-status")
                .color(t.text),
        )
        .child(pre_commit_section(ui, k))
        .child(small(k, "配置自动保存，无需手动编辑配置文件。"))
}

fn check_option(
    k: &Kit,
    key: &str,
    field: &'static str,
    name: &str,
    checked: bool,
    can_click: bool,
) -> El {
    row()
        .key(key)
        .gap(6.0)
        .items_center()
        .child(check_box(
            k,
            format!("{key}-box"),
            name,
            checked,
            false,
            can_click,
            move |ui: &mut Ui| ui.pre_commit_toggle(field),
        ))
        .child(text(name).font(k.ty.body).color(k.c.text_base))
}

fn pre_commit_section(ui: &Ui, k: &Kit) -> El {
    let enabled = ui.pre_commit_enabled;
    let busy = ui.busy || ui.projects_loading;
    let can_click = enabled && !busy;
    let mut nodes = vec![
        text("提交前检查 (Pre-Commit)")
            .font(TextStyle::new(16.0, 700.0))
            .color(k.c.text_base),
        small(
            k,
            "提交前按暂存文件自动检测并执行格式检查，未通过时阻止提交并展示详情（仅检查，不修改文件）。",
        ),
        check_option(
            k,
            "pre-commit-enabled",
            "enabled",
            "启用提交前检查",
            ui.pre_commit_enabled,
            true,
        ),
        row()
            .key("pre-commit-languages")
            .gap(16.0)
            .items_center()
            .child(check_option(
                k,
                "pre-commit-rust",
                "rust",
                "Rust (cargo fmt --check)",
                ui.pre_commit_rust,
                can_click,
            ))
            .child(check_option(
                k,
                "pre-commit-go",
                "go",
                "Go (gofmt -l)",
                ui.pre_commit_go,
                can_click,
            ))
            .child(check_option(
                k,
                "pre-commit-js",
                "js",
                "JS/TS (biome / prettier / eslint)",
                ui.pre_commit_js,
                can_click,
            )),
    ];
    if let Some(s) = ui.snapshot() {
        nodes.push(small(k, format!("当前仓库：{}", s.root)));
        nodes.push(
            TextInput::new(&ui.pre_commit_repo_cmd_input)
                .label("当前仓库自定义命令（可选，填写后覆盖自动检测）")
                .placeholder("例如：cargo fmt --manifest-path shared/core/Cargo.toml -- --check")
                .width(None)
                .disabled(busy || !enabled)
                .on_edit(|ui: &mut Ui| &mut ui.pre_commit_repo_cmd_input)
                .on_submit(|ui: &mut Ui, _| ui.pre_commit_save_repo_cmd())
                .build(k)
                .key("pre-commit-repo-command"),
        );
        nodes.push(
            row()
                .key("pre-commit-repo-actions")
                .gap(8.0)
                .child(button(
                    k,
                    "pre-commit-save-repo-cmd",
                    "保存仓库命令",
                    !busy && enabled,
                    |ui: &mut Ui| ui.pre_commit_save_repo_cmd(),
                ))
                .child(button(
                    k,
                    "pre-commit-clear-repo-cmd",
                    "恢复自动检测",
                    !busy && enabled,
                    |ui: &mut Ui| ui.pre_commit_clear_repo_cmd(),
                )),
        );
    }
    col()
        .key("pre-commit-settings")
        .w_full()
        .gap(10.0)
        .child(rule(k))
        .children(nodes)
}
