use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountProfile {
    pub user_id: String,
    pub username: String,
    pub email: String,
    pub provider: String,
    pub avatar_initials: String,
}

/// Validates usernames matching AxePower.Core.Services.Accounts.UsernameRules.
pub fn validate_username(raw: &str) -> Result<String, String> {
    let u = raw.trim();
    if u.len() < 3 {
        return Err("Username must be at least 3 characters.".to_string());
    }
    if u.len() > 24 {
        return Err("Username must be 24 characters or fewer.".to_string());
    }
    if !u
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return Err("Username may contain only letters, digits, '_' and '-'.".to_string());
    }
    let reserved = ["admin", "administrator", "root", "system", "axepower", "support"];
    if reserved.iter().any(|r| u.eq_ignore_ascii_case(r)) {
        return Err("That username is reserved.".to_string());
    }
    Ok(u.to_string())
}

pub fn initials_for(name: &str) -> String {
    let words: Vec<&str> = name.split_whitespace().filter(|w| !w.is_empty()).collect();
    match words.len() {
        0 => "AX".to_string(),
        1 => words[0].chars().take(2).collect::<String>().to_uppercase(),
        _ => {
            let a = words[0].chars().next().unwrap_or('A');
            let b = words[1].chars().next().unwrap_or('X');
            format!("{a}{b}").to_uppercase()
        }
    }
}
