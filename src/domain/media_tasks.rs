use crate::domain::task::{Task, TaskCategory};

fn media_task(id: &'static str, name: &'static str, description: &'static str) -> Task {
    Task {
        id,
        name,
        description,
        category: TaskCategory::Media,
        default_selected: true,
    }
}

/// Returns tasks belonging to the media category.
pub fn get_tasks() -> Vec<Task> {
    vec![
        media_task(
            "install_anime4k",
            "Install Anime4K Shaders",
            "Deploys bundled Anime4K shaders, hotkeys, and default preset for mpv",
        ),
        media_task(
            "set_mpv_lang",
            "MPV Audio & Subtitle Lang",
            "Sets Japanese audio and English subtitle defaults for mpv",
        ),
        media_task(
            "setup_kotonoha",
            "Kotonoha Sentence Miner",
            "Installs kotonoha Japanese immersion i+1 sentence miner",
        ),
        media_task(
            "setup_mpd",
            "MPD Music Player Daemon",
            "Installs Music Player Daemon and configures user systemd service",
        ),
        media_task(
            "setup_mpv_resume",
            "MPV Playback Resume",
            "Configures mpv playback resume and folder auto-playlist",
        ),
        media_task(
            "setup_mpv_youtube",
            "MPV YouTube Quality Profiles",
            "Configures optimal yt-dlp streaming formats for mpv",
        ),
        media_task(
            "setup_otopod",
            "Otopod Audio Condenser",
            "Installs otopod audio condenser for anime immersion",
        ),
        media_task(
            "setup_ototune",
            "Ototune Pitch Profiler",
            "Installs ototune Japanese pitch accent training utility",
        ),
        media_task(
            "setup_subsink",
            "Subsink Subtitle Syncer",
            "Installs automatic Japanese subtitle synchronization tool",
        ),
    ]
}
