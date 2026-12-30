<div align="center">

# Omarchy Dotfiles

**A simple terminal installer for my Arch Linux (Omarchy) desktop, shell tools, and daily apps.**

[![Download Latest](https://img.shields.io/badge/Download-Latest_Release-89b4fa?style=for-the-badge&logo=github&logoColor=1e1e2e)](https://github.com/Praveensenpai/dotfiles/releases/latest)
[![Quick Start](https://img.shields.io/badge/Quick_Start-Install-a6e3a1?style=for-the-badge&logo=archlinux&logoColor=1e1e2e)](#quick-start)
[![Usage](https://img.shields.io/badge/Usage-Commands-cba6f7?style=for-the-badge&logo=gnubash&logoColor=1e1e2e)](#usage)
[![Report Issue](https://img.shields.io/badge/Support-Issues-f38ba8?style=for-the-badge&logo=github&logoColor=1e1e2e)](https://github.com/Praveensenpai/dotfiles/issues)

![Release](https://img.shields.io/github/v/release/Praveensenpai/dotfiles?style=flat-square&color=cba6f7)
![Platform](https://img.shields.io/badge/Platform-Arch%20%2F%20Omarchy-FCC624?style=flat-square&logo=archlinux&logoColor=black)
![License](https://img.shields.io/badge/License-MIT-89b4fa?style=flat-square)

</div>

---

## <img src="https://api.iconify.design/lucide/play-circle.svg?color=%23cba6f7" width="18" height="18" align="absmiddle" /> Showcase

<div align="center">
  <img src="assets/showcase.gif" alt="dotfiles showcase" width="820" />
</div>

---

## <img src="https://api.iconify.design/lucide/sparkles.svg?color=%23cba6f7" width="18" height="18" align="absmiddle" /> Features

| | Feature | What it does |
| :---: | :--- | :--- |
| <img src="https://api.iconify.design/lucide/check-square.svg?color=%23a6e3a1" width="16" height="16" /> | **Pick What You Want** | Choose individual setup tasks or run the defaults in one go. |
| <img src="https://api.iconify.design/lucide/shield-check.svg?color=%2389b4fa" width="16" height="16" /> | **Respects Your Identity** | Sets `main` as your default Git branch without changing your name or email. |
| <img src="https://api.iconify.design/lucide/monitor.svg?color=%23f9e2af" width="16" height="16" /> | **Desktop Ready** | Configures Hyprland, Kitty, battery limits, Japanese typing, and power controls. |
| <img src="https://api.iconify.design/lucide/terminal.svg?color=%23cba6f7" width="16" height="16" /> | **Modern Shell** | Sets up Starship, `ble.sh`, `eza`, `bat`, `fzf`, `zoxide`, and `toss`. |
| <img src="https://api.iconify.design/lucide/eye.svg?color=%2389b4fa" width="16" height="16" /> | **Safe Preview** | Test the full flow with `--dry-run` before anything changes. |

---

## <img src="https://api.iconify.design/lucide/download.svg?color=%2389b4fa" width="18" height="18" align="absmiddle" /> Quick Start

```bash
curl -fsSL https://raw.githubusercontent.com/Praveensenpai/dotfiles/main/remote-install.sh | bash
```

Update anytime:

```bash
omarchy-dotfiles update
```

<details>
<summary>Build from source</summary>

```bash
git clone https://github.com/Praveensenpai/dotfiles.git ~/dotfiles
cd ~/dotfiles && cargo build --release
```

</details>

---

## <img src="https://api.iconify.design/lucide/terminal.svg?color=%23a6e3a1" width="18" height="18" align="absmiddle" /> Usage

```bash
omarchy-dotfiles            # Open interactive picker
omarchy-dotfiles --list     # List every available task
omarchy-dotfiles --dry-run  # Preview without making changes
omarchy-dotfiles --all      # Run all default tasks
```

---

## License

MIT License · [Praveensenpai](https://github.com/Praveensenpai)
