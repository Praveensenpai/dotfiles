use anyhow::Result;
use tokio::sync::mpsc;

use crate::infra::cmd;
use crate::infra::env_util::{home_dir, user_name};
use crate::infra::fs_util;
use crate::infra::runner::RunnerEvent;

/// Executes a core task by its unique task ID.
pub async fn execute(id: &str, tx: &mpsc::Sender<RunnerEvent>) -> Result<()> {
    match id {
        "install_essential_apps" => install_essential_apps(tx).await,
        "install_jdk" => install_jdk(tx).await,
        "install_uv" => cmd::run_curl_bash("https://astral.sh/uv/install.sh", tx, id).await,
        "setup_android_sdk" => setup_android_sdk(),
        "setup_docker" => setup_docker(tx).await,
        "setup_editor" => setup_editor(),
        "setup_blesh" => setup_blesh(tx).await,
        "setup_cli_tools" => setup_cli_tools(tx).await,
        "setup_fzf_keybinds" => setup_fzf_keybinds(tx).await,
        "setup_git_config" => setup_git_config(tx).await,
        "setup_github_ssh" => setup_github_ssh(tx).await,
        "setup_zoxide" => setup_zoxide(tx).await,
        _ => Ok(()),
    }
}

async fn install_essential_apps(tx: &mpsc::Sender<RunnerEvent>) -> Result<()> {
    cmd::run_pacman(
        &[
            "mpv",
            "anki",
            "qbittorrent",
            "wget",
            "neovim",
            "firefox",
            "yazi",
            "zoxide",
            "rust",
        ],
        tx,
        "install_essential_apps",
    )
    .await
}

async fn install_jdk(tx: &mpsc::Sender<RunnerEvent>) -> Result<()> {
    cmd::run_pacman(&["jdk21-openjdk"], tx, "install_jdk").await?;
    let jconsole = home_dir().join(".local/share/applications/openjdk-21-jconsole.desktop");
    let jshel = home_dir().join(".local/share/applications/openjdk-21-jshell.desktop");
    fs_util::ensure_line(&jconsole, "NoDisplay=true")?;
    fs_util::ensure_line(&jshel, "NoDisplay=true")?;
    Ok(())
}

fn setup_android_sdk() -> Result<()> {
    let bashrc = home_dir().join(".bashrc");
    fs_util::ensure_line(&bashrc, "export ANDROID_HOME=$HOME/Android/Sdk")?;
    fs_util::ensure_line(
        &bashrc,
        "export PATH=$PATH:$ANDROID_HOME/cmdline-tools/latest/bin:$ANDROID_HOME/platform-tools",
    )?;
    Ok(())
}

async fn setup_docker(tx: &mpsc::Sender<RunnerEvent>) -> Result<()> {
    cmd::run_sudo(
        "systemctl",
        &["enable", "--now", "docker.socket"],
        tx,
        "setup_docker",
    )
    .await?;
    cmd::run_sudo(
        "usermod",
        &["-aG", "docker", &user_name()],
        tx,
        "setup_docker",
    )
    .await
}

fn setup_editor() -> Result<()> {
    let bashrc = home_dir().join(".bashrc");
    fs_util::ensure_line(&bashrc, "export EDITOR=nvim")?;
    fs_util::ensure_line(&bashrc, "export VISUAL=nvim")?;
    Ok(())
}

async fn setup_blesh(tx: &mpsc::Sender<RunnerEvent>) -> Result<()> {
    const NIGHTLY: &str =
        "https://github.com/akinomyoga/ble.sh/releases/download/nightly/ble-nightly.tar.xz";
    let system_ble = std::path::PathBuf::from("/usr/share/blesh/ble.sh");
    let local_ble = home_dir().join(".local/share/blesh/ble.sh");

    if !local_ble.exists() && !system_ble.exists() {
        let script = format!(
            "set -eu; tmp=$(mktemp -d); trap 'rm -rf \"$tmp\"' EXIT; curl -fsSL '{NIGHTLY}' | tar -xJ -C \"$tmp\"; mkdir -p \"$HOME/.local/share\"; rm -rf \"$HOME/.local/share/blesh\"; mv \"$tmp/ble-nightly\" \"$HOME/.local/share/blesh\""
        );
        cmd::run("bash", &["-c", &script], tx, "setup_blesh").await?;
    }

    let source_line = if local_ble.exists() {
        "[[ $- == *i* ]] && source ~/.local/share/blesh/ble.sh"
    } else {
        "[[ $- == *i* ]] && source /usr/share/blesh/ble.sh"
    };
    fs_util::ensure_line(&home_dir().join(".bashrc"), source_line)
}

async fn setup_cli_tools(tx: &mpsc::Sender<RunnerEvent>) -> Result<()> {
    cmd::run_pacman(&["eza", "bat"], tx, "setup_cli_tools").await?;
    let bashrc = home_dir().join(".bashrc");
    fs_util::ensure_line(&bashrc, "alias ll='eza -la --icons'")?;
    fs_util::ensure_line(&bashrc, "alias ls='eza --icons'")?;
    fs_util::ensure_line(&bashrc, "alias cat='bat'")?;
    fs_util::ensure_line(&bashrc, "alias poweroff='systemctl hibernate'")?;
    fs_util::ensure_line(&bashrc, "alias shutdown='systemctl hibernate'")?;
    fs_util::ensure_line(&bashrc, "alias cold-poweroff='command poweroff'")?;
    Ok(())
}

async fn setup_fzf_keybinds(tx: &mpsc::Sender<RunnerEvent>) -> Result<()> {
    cmd::run_pacman(&["fzf"], tx, "setup_fzf_keybinds").await?;
    let bashrc = home_dir().join(".bashrc");
    fs_util::ensure_line(&bashrc, "eval \"$(fzf --bash)\"")?;
    Ok(())
}

async fn setup_git_config(tx: &mpsc::Sender<RunnerEvent>) -> Result<()> {
    cmd::run(
        "git",
        &["config", "--global", "init.defaultBranch", "main"],
        tx,
        "setup_git_config",
    )
    .await
}

async fn setup_github_ssh(tx: &mpsc::Sender<RunnerEvent>) -> Result<()> {
    const TASK: &str = "setup_github_ssh";
    let ssh_dir = home_dir().join(".ssh");
    std::fs::create_dir_all(&ssh_dir)?;
    let private_key = ssh_dir.join("id_ed25519");
    let public_key = ssh_dir.join("id_ed25519.pub");

    if !public_key.exists() {
        cmd::run(
            "ssh-keygen",
            &[
                "-t",
                "ed25519",
                "-C",
                "git@github.com",
                "-f",
                &private_key.to_string_lossy(),
                "-N",
                "",
            ],
            tx,
            TASK,
        )
        .await?;
    }

    let agent = "eval \"$(ssh-agent -s)\" >/dev/null 2>&1; ssh-add \"$HOME/.ssh/id_ed25519\" >/dev/null 2>&1 || true";
    let _ = cmd::run("bash", &["-c", agent], tx, TASK).await;

    let key = std::fs::read_to_string(&public_key).unwrap_or_default();
    for line in [
        format!("Public key: {}", key.trim()),
        "Add it at https://github.com/settings/ssh/new (Authentication Key)".to_string(),
        "Verify with: ssh -T git@github.com".to_string(),
    ] {
        let _ = tx
            .send(RunnerEvent::TaskProgress {
                id: TASK.to_string(),
                line,
            })
            .await;
    }
    Ok(())
}

async fn setup_zoxide(tx: &mpsc::Sender<RunnerEvent>) -> Result<()> {
    cmd::run_pacman(&["zoxide"], tx, "setup_zoxide").await?;
    let bashrc = home_dir().join(".bashrc");
    fs_util::ensure_line(&bashrc, "eval \"$(zoxide init bash)\"")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn setup_git_config_leaves_user_identity_untouched() -> Result<()> {
        let cfg = std::env::temp_dir().join(format!("dotfiles-gitcfg-{}", std::process::id()));
        let _ = std::fs::remove_file(&cfg);
        std::fs::write(&cfg, "")?;
        let prev = std::env::var_os("GIT_CONFIG_GLOBAL");
        std::env::set_var("GIT_CONFIG_GLOBAL", &cfg);

        let (tx, _rx) = mpsc::channel(16);
        let unset_res = setup_git_config(&tx).await;
        let unset_contents = std::fs::read_to_string(&cfg)?;

        std::fs::write(
            &cfg,
            "[user]\n\tname = Custom User\n\temail = custom@example.com\n",
        )?;
        let preset_res = setup_git_config(&tx).await;
        let preset_contents = std::fs::read_to_string(&cfg)?;

        if let Some(val) = prev {
            std::env::set_var("GIT_CONFIG_GLOBAL", val);
        } else {
            std::env::remove_var("GIT_CONFIG_GLOBAL");
        }
        let _ = std::fs::remove_file(&cfg);

        unset_res?;
        preset_res?;
        assert!(unset_contents.contains("defaultBranch = main"));
        assert!(!unset_contents.contains("name ="));
        assert!(!unset_contents.contains("email ="));
        assert!(preset_contents.contains("defaultBranch = main"));
        assert!(preset_contents.contains("name = Custom User"));
        assert!(preset_contents.contains("email = custom@example.com"));
        Ok(())
    }
}
