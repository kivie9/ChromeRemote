use anyhow::{Context, Result};
use rusqlite::{params, OptionalExtension, Row};

use crate::utils::now_timestamp;

use super::models::{Rule, RuleUpsert};
use super::Database;

const RULE_SELECT_SQL: &str =
    "SELECT id, name, description, match_mode, ai_prompt, ai_generate_reply,
            must_keywords, any_keywords, exclude_keywords,
            regex_pattern, ignore_accents, reply_templates, created_at
     FROM rules";

fn map_rule_row(r: &Row) -> rusqlite::Result<Rule> {
    let raw_tpl: String = r.get(11)?;
    let templates: Vec<String> = serde_json::from_str(&raw_tpl).unwrap_or_default();
    Ok(Rule {
        id: r.get(0)?,
        name: r.get(1)?,
        description: r.get(2)?,
        match_mode: r.get(3)?,
        ai_prompt: r.get(4)?,
        ai_generate_reply: r.get::<_, i64>(5)? != 0,
        must_keywords: r.get(6)?,
        any_keywords: r.get(7)?,
        exclude_keywords: r.get(8)?,
        regex_pattern: r.get(9)?,
        ignore_accents: r.get::<_, i64>(10)? != 0,
        reply_templates: templates,
        created_at: r.get(12)?,
    })
}

impl Database {
    pub fn list_rules(&self) -> Result<Vec<Rule>> {
        let conn = self.lock_conn()?;
        let sql = format!("{} ORDER BY id DESC", RULE_SELECT_SQL);
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt
            .query_map([], map_rule_row)?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn get_rule(&self, id: i64) -> Result<Rule> {
        let conn = self.lock_conn()?;
        let sql = format!("{} WHERE id = ?1", RULE_SELECT_SQL);
        conn.query_row(&sql, [id], map_rule_row)
            .optional()?
            .with_context(|| format!("Không tìm thấy quy tắc ID {}", id))
    }

    pub fn upsert_rule(&self, input: &RuleUpsert) -> Result<i64> {
        let conn = self.lock_conn()?;
        let tpl_json = serde_json::to_string(&input.reply_templates)?;
        if let Some(id) = input.id {
            conn.execute(
                "UPDATE rules SET name=?1, description=?2, match_mode=?3, ai_prompt=?4,
                 ai_generate_reply=?5, must_keywords=?6, any_keywords=?7,
                 exclude_keywords=?8, regex_pattern=?9, ignore_accents=?10, reply_templates=?11
                 WHERE id=?12",
                params![
                    input.name,
                    input.description,
                    input.match_mode,
                    input.ai_prompt,
                    if input.ai_generate_reply { 1 } else { 0 },
                    input.must_keywords,
                    input.any_keywords,
                    input.exclude_keywords,
                    input.regex_pattern,
                    if input.ignore_accents { 1 } else { 0 },
                    tpl_json,
                    id
                ],
            )?;
            Ok(id)
        } else {
            let now = now_timestamp();
            conn.execute(
                "INSERT INTO rules (name, description, match_mode, ai_prompt, ai_generate_reply,
                 must_keywords, any_keywords, exclude_keywords,
                 regex_pattern, ignore_accents, reply_templates, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
                params![
                    input.name,
                    input.description,
                    input.match_mode,
                    input.ai_prompt,
                    if input.ai_generate_reply { 1 } else { 0 },
                    input.must_keywords,
                    input.any_keywords,
                    input.exclude_keywords,
                    input.regex_pattern,
                    if input.ignore_accents { 1 } else { 0 },
                    tpl_json,
                    now
                ],
            )?;
            Ok(conn.last_insert_rowid())
        }
    }

    pub fn delete_rule(&self, id: i64) -> Result<()> {
        let conn = self.lock_conn()?;
        conn.execute("DELETE FROM rules WHERE id = ?1", [id])?;
        Ok(())
    }
}
