use tauri::State;

use crate::db::{Rule, RuleUpsert};
use crate::facebook::evaluate_content_with_rule;
use crate::matcher::{evaluate_match, MatchOutcome, MatchRuleInput};

use super::AppState;

#[tauri::command]
pub fn list_rules(state: State<'_, AppState>) -> Result<Vec<Rule>, String> {
    state.db.list_rules().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn upsert_rule(state: State<'_, AppState>, input: RuleUpsert) -> Result<i64, String> {
    state.db.upsert_rule(&input).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_rule(state: State<'_, AppState>, id: i64) -> Result<(), String> {
    state.db.delete_rule(id).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn test_rule_match(
    state: State<'_, AppState>,
    content: String,
    rule_id: Option<i64>,
    rule: Option<MatchRuleInput>,
) -> Result<MatchOutcome, String> {
    if let Some(id) = rule_id {
        let r = state.db.get_rule(id).map_err(|e| e.to_string())?;
        let settings = state.load_settings()?;
        return evaluate_content_with_rule(&settings, &content, &r)
            .await
            .map_err(|e| e.to_string());
    }

    let fallback = rule.ok_or_else(|| "Thiếu dữ liệu quy tắc kiểm thử".to_string())?;
    Ok(evaluate_match(&content, &fallback))
}
