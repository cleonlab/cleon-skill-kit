//! Embedded skill scaffolding templates.
//!
//! Templates are included at compile time via `include_str!` so that the
//! resulting binary is fully self-contained and works offline.

#[derive(Debug)]
pub struct SkillTemplate {
    pub manifest_json: &'static str,
    pub handler_rs: &'static str,
    pub readme_md: &'static str,
    pub gitignore: &'static str,
    pub cargo_toml: &'static str,
}

pub const SKILL_TEMPLATE: SkillTemplate = SkillTemplate {
    manifest_json: include_str!("../../templates/manifest.json"),
    handler_rs: include_str!("../../templates/handler.rs"),
    readme_md: include_str!("../../templates/README.md"),
    gitignore: include_str!("../../templates/_gitignore"),
    cargo_toml: include_str!("../../templates/Cargo.toml.tpl"),
};

/// Render a template by substituting `{{name}}` placeholders with the skill
/// id. Only `{{name}}` is supported — the templates are designed to be
/// minimal and explicit, not a full Handlebars surface.
pub fn render(template: &str, skill_id: &str) -> String {
    template.replace("{{name}}", skill_id)
}
