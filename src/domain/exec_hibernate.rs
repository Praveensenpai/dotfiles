use anyhow::Result;
use std::path::Path;
use tokio::sync::mpsc;

use crate::infra::cmd;
use crate::infra::env_util::home_dir;
use crate::infra::fs_util;
use crate::infra::runner::RunnerEvent;

const TASK_ID: &str = "setup_poweroff_hibernation";

const UPOWER_CONF: &str = "[UPower]\n\
PercentageLow=20.0\n\
PercentageCritical=15.0\n\
PercentageAction=10.0\n\
CriticalPowerAction=Hibernate\n";

const LOGIND_LID_CONF: &str = "[Login]\n\
HandleLidSwitch=suspend-then-hibernate\n\
HandleLidSwitchDocked=ignore\n";

const SLEEP_DELAY_CONF: &str = "[Sleep]\n\
AllowSuspendThenHibernate=yes\n\
HibernateDelaySec=15min\n";

const IDLE_DIM_SCRIPT: &str = include_str!("../../assets/hibernate/omarchy-idle-dim");
const IDLE_SUSPEND_SCRIPT: &str = include_str!("../../assets/hibernate/omarchy-idle-suspend");
const HYPRIDLE_CONF: &str = include_str!("../../assets/hibernate/hypridle.conf");

const SYSTEM_CONFIGS: [(&str, &str, &str); 3] = [
    (
        "99-critical-hibernate.conf",
        UPOWER_CONF,
        "/etc/UPower/UPower.conf.d/99-critical-hibernate.conf",
    ),
    (
        "60-lid-hibernate.conf",
        LOGIND_LID_CONF,
        "/etc/systemd/logind.conf.d/60-lid-hibernate.conf",
    ),
    (
        "60-hibernate-delay.conf",
        SLEEP_DELAY_CONF,
        "/etc/systemd/sleep.conf.d/60-hibernate-delay.conf",
    ),
];

/// Configures lid-close and idle `suspend-then-hibernate` (15m), low-battery hibernation, and shutdown aliases.
pub async fn execute(tx: &mpsc::Sender<RunnerEvent>) -> Result<()> {
    for (name, content, dest) in SYSTEM_CONFIGS {
        install_root_config(name, content, dest, tx).await?;
    }

    let _ = cmd::run_sudo("systemctl", &["try-restart", "upower.service"], tx, TASK_ID).await;
    let _ = cmd::run_sudo("systemctl", &["reload", "systemd-logind"], tx, TASK_ID).await;

    cmd::run_pacman(&["hypridle"], tx, TASK_ID).await?;

    let home = home_dir();
    install_idle_config(&home)?;
    enable_hypridle_service(tx).await;

    patch_omarchy_menu(&home)?;
    ensure_hibernate_aliases(&home)?;

    let _ = cmd::run("omarchy", &["menu", "refresh"], tx, TASK_ID).await;
    Ok(())
}

/// Deploys the idle-dim, idle-suspend guard scripts, and `hypridle.conf` under `home`.
pub fn install_idle_config(home: &Path) -> Result<()> {
    let assets = [
        (".local/bin/omarchy-idle-dim", IDLE_DIM_SCRIPT, true),
        (".local/bin/omarchy-idle-suspend", IDLE_SUSPEND_SCRIPT, true),
        (".config/hypr/hypridle.conf", HYPRIDLE_CONF, false),
    ];
    fs_util::deploy_assets(home, &assets)
}

async fn enable_hypridle_service(tx: &mpsc::Sender<RunnerEvent>) {
    let _ = cmd::run("systemctl", &["--user", "daemon-reload"], tx, TASK_ID).await;
    let _ = cmd::run(
        "systemctl",
        &["--user", "enable", "--now", "hypridle.service"],
        tx,
        TASK_ID,
    )
    .await;
    let _ = cmd::run(
        "systemctl",
        &["--user", "restart", "hypridle.service"],
        tx,
        TASK_ID,
    )
    .await;
}

async fn install_root_config(
    stage_name: &str,
    content: &str,
    dest: &str,
    tx: &mpsc::Sender<RunnerEvent>,
) -> Result<()> {
    let tmp = std::env::temp_dir().join(format!("omarchy-dotfiles-{stage_name}"));
    fs_util::write_file(&tmp, content)?;
    let tmp_str = tmp.to_string_lossy().to_string();
    let res = cmd::run_sudo("install", &["-Dm", "0644", &tmp_str, dest], tx, TASK_ID).await;
    let _ = std::fs::remove_file(&tmp);
    res
}

fn patch_omarchy_menu(home: &Path) -> Result<()> {
    let ext_dir = home.join(".config/omarchy/extensions");
    if !ext_dir.exists() {
        std::fs::create_dir_all(&ext_dir)?;
    }

    let menu_jsonc = ext_dir.join("omarchy-menu.jsonc");
    let menu_item = concat!(
        "  \"system.shutdown\": {\n",
        "    \"icon\": \"󰐥\",\n",
        "    \"label\": \"Shutdown (Hibernate)\",\n",
        "    \"description\": \"Hibernate and save session state to disk\",\n",
        "    \"action\": \"systemctl hibernate\"\n",
        "  }\n",
    );

    if !menu_jsonc.exists() {
        return fs_util::write_file(&menu_jsonc, &format!("{{\n{menu_item}}}\n"));
    }

    let existing = std::fs::read_to_string(&menu_jsonc)?;
    if existing.contains("system.shutdown") {
        return Ok(());
    }

    let updated = if let Some(last_brace) = existing.rfind('}') {
        let (prefix, suffix) = existing.split_at(last_brace);
        format!("{prefix}{menu_item}{suffix}")
    } else {
        format!("{{\n{menu_item}}}\n")
    };
    fs_util::write_file(&menu_jsonc, &updated)
}

fn ensure_hibernate_aliases(home: &Path) -> Result<()> {
    let bashrc = home.join(".bashrc");
    for alias in [
        "alias poweroff='systemctl hibernate'",
        "alias shutdown='systemctl hibernate'",
        "alias cold-poweroff='command poweroff'",
    ] {
        fs_util::ensure_line(&bashrc, alias)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lid_config_enables_suspend_then_hibernate_and_preserves_docked() {
        assert!(LOGIND_LID_CONF.contains("[Login]"));
        assert!(LOGIND_LID_CONF.contains("HandleLidSwitch=suspend-then-hibernate"));
        assert!(LOGIND_LID_CONF.contains("HandleLidSwitchDocked=ignore"));
    }

    #[test]
    fn sleep_config_sets_fifteen_minute_hibernate_delay() {
        assert!(SLEEP_DELAY_CONF.contains("[Sleep]"));
        assert!(SLEEP_DELAY_CONF.contains("AllowSuspendThenHibernate=yes"));
        assert!(SLEEP_DELAY_CONF.contains("HibernateDelaySec=15min"));
    }

    #[test]
    fn upower_config_hibernates_on_critical_battery() {
        assert!(UPOWER_CONF.contains("PercentageCritical=15.0"));
        assert!(UPOWER_CONF.contains("PercentageAction=10.0"));
        assert!(UPOWER_CONF.contains("CriticalPowerAction=Hibernate"));
    }

    #[test]
    fn idle_config_deploys_battery_guard_and_hypridle() {
        assert!(IDLE_DIM_SCRIPT.contains("brightnessctl -q -c backlight -s set 0%"));
        assert!(IDLE_DIM_SCRIPT.contains("brightnessctl -q -c backlight -r"));
        assert!(IDLE_SUSPEND_SCRIPT.contains("systemctl suspend-then-hibernate"));
        assert!(IDLE_SUSPEND_SCRIPT.contains("stay-awake"));
        assert!(HYPRIDLE_CONF.contains("timeout = 120"));
        assert!(HYPRIDLE_CONF.contains("omarchy-idle-dim dim"));
        assert!(HYPRIDLE_CONF.contains("timeout = 900"));
        assert!(HYPRIDLE_CONF.contains("omarchy-idle-suspend"));

        let dir = fs_util::test_dir("hibernate-idle");
        assert!(install_idle_config(&dir).is_ok());
        assert!(install_idle_config(&dir).is_ok());

        let dim_script = dir.join(".local/bin/omarchy-idle-dim");
        let suspend_script = dir.join(".local/bin/omarchy-idle-suspend");
        let conf = dir.join(".config/hypr/hypridle.conf");
        assert!(dim_script.exists());
        assert!(suspend_script.exists());
        assert!(conf.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn menu_and_aliases_patch_idempotently() {
        let dir = fs_util::test_dir("hibernate");
        assert!(patch_omarchy_menu(&dir).is_ok());
        assert!(patch_omarchy_menu(&dir).is_ok());
        let menu =
            std::fs::read_to_string(dir.join(".config/omarchy/extensions/omarchy-menu.jsonc"))
                .unwrap_or_default();
        assert_eq!(menu.matches("system.shutdown").count(), 1);

        assert!(ensure_hibernate_aliases(&dir).is_ok());
        assert!(ensure_hibernate_aliases(&dir).is_ok());
        let bashrc = std::fs::read_to_string(dir.join(".bashrc")).unwrap_or_default();
        assert_eq!(
            bashrc
                .matches("alias poweroff='systemctl hibernate'")
                .count(),
            1
        );
        assert_eq!(
            bashrc
                .matches("alias cold-poweroff='command poweroff'")
                .count(),
            1
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
