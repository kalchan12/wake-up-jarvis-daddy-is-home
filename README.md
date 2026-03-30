# Jarvis Background Voice Assistant

A lightweight background voice automation script written for Debain based distro. Using `vosk`, it continuously listens without an internet connection for preset trigger phrases like **"wake up daddys home"**, and spawns terminal applications locally in response.

## Prerequisites

- Linux system (Debian/Ubuntu/Mint) with standard audio inputs (`pulseaudio`/`alsa`/`pipewire`)
- Python 3.10+
- A working microphone

## Installation

This codebase uses an automated shell script to download the ~40MB English AI model and install all dependencies:

```bash
chmod +x setup.sh
./setup.sh
```

## Usage

Once setup completes, spin up the listener from within the virtual environment:

```bash
source venv/bin/activate
python3 voice_assistant.py
```

The terminal will report `Voice Assistant is ALIVE and LISTENING in the background`.

### Adding/Modifying Built-In Commands

To adjust what phrases are captured and what apps open, edit `config.json`. The syntax allows multiple phrasing variants dropping punctuation (like missing apostrophes):

```json
{
    "phrases": [
        "wake up daddys home",
        "wake up daddy's home"
    ],
    "apps": [
        "brave-browser",
        "gnome-terminal",
        "telegram-desktop",
        "antigravity"
    ]
}
```

*Note: The actual `apps` names map directly to command line aliases present in bash (`gnome-terminal`, `code`, `telegram-desktop`, etc).*

## System Boot Deployment (Optional)

We also include a sample `systemd` service (`voice-assistant.service`) configuration so you can boot it silently in the background when logging into your Linux system instead of keeping a bash terminal window open!
