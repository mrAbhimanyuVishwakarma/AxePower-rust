use crate::models::CommandResult;
use crate::services::processes::open_url_safe;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DebloatToolItem {
    pub id: String,
    pub name: String,
    pub author: String,
    pub description: String,
    pub homepage_url: String,
    pub command_preview: String,
    pub windows_only: bool,
    pub risk_note: String,
}

pub fn debloat_tools() -> Vec<DebloatToolItem> {
    vec![
        DebloatToolItem {
            id: "debloat_win11".into(),
            name: "Win11Debloat".into(),
            author: "Raphire".into(),
            description: "Simple PowerShell script to remove pre-installed bloatware apps, disable telemetry, and streamline Windows 10/11.".into(),
            homepage_url: "https://github.com/Raphire/Win11Debloat".into(),
            command_preview: "powershell -ExecutionPolicy Bypass -Command \"& ([scriptblock]::Create((irm 'https://debloat.raphi.re/')))\"".into(),
            windows_only: true,
            risk_note: "Third-party script whose changes AxePower cannot enumerate or undo automatically.".into(),
        },
        DebloatToolItem {
            id: "debloat_winutil".into(),
            name: "WinUtil".into(),
            author: "Chris Titus Tech".into(),
            description: "Interactive Windows toolbox for installs, debloat tweaks, updates policy, and config fixes.".into(),
            homepage_url: "https://github.com/ChrisTitusTech/winutil".into(),
            command_preview: "powershell -ExecutionPolicy Bypass -Command \"irm https://christitus.com/win | iex\"".into(),
            windows_only: true,
            risk_note: "Third-party script. Review every toggle before applying.".into(),
        },
    ]
}

pub fn launch_debloat_tool(tool: &DebloatToolItem) -> CommandResult {
    #[cfg(windows)]
    {
        match tool.id.as_str() {
            "debloat_win11" => crate::services::processes::run_program(
                "powershell",
                &[
                    "-NoProfile",
                    "-ExecutionPolicy",
                    "Bypass",
                    "-Command",
                    "Start-Process powershell -Verb RunAs -ArgumentList '-NoExit -ExecutionPolicy Bypass -Command \"& ([scriptblock]::Create((irm https://debloat.raphi.re/)))\"'",
                ],
            ),
            "debloat_winutil" => crate::services::processes::run_program(
                "powershell",
                &[
                    "-NoProfile",
                    "-ExecutionPolicy",
                    "Bypass",
                    "-Command",
                    "Start-Process powershell -Verb RunAs -ArgumentList '-NoExit -ExecutionPolicy Bypass -Command \"irm https://christitus.com/win | iex\"'",
                ],
            ),
            _ => {
                let _ = open_url_safe(&tool.homepage_url);
                CommandResult::ok(&tool.id, "Opened homepage in browser.", 0)
            }
        }
    }
    #[cfg(not(windows))]
    {
        let _ = open_url_safe(&tool.homepage_url);
        CommandResult::ok(
            &tool.id,
            format!(
                "{} is a Windows PowerShell script. Opened {} in browser for reference.",
                tool.name, tool.homepage_url
            ),
            0,
        )
    }
}
