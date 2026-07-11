#!/usr/bin/env python3
import os
import sys
import json
import queue
import shlex
import subprocess
import threading
import time

try:
    import sounddevice as sd
    from vosk import Model, KaldiRecognizer
except ImportError:
    print("Dependencies missing. Please run ./setup.sh and source venv/bin/activate.")
    sys.exit(1)

# Paths
CONFIG_PATH = "config.json"
MODEL_PATH = "model"

q = queue.Queue()

def callback(indata, frames, time, status):
    """This is called (from a separate thread) for each audio block."""
    if status:
        print(status, file=sys.stderr)
    q.put(bytes(indata))

def load_config():
    if not os.path.exists(CONFIG_PATH):
        print(f"Error: {CONFIG_PATH} not found.")
        sys.exit(1)
    with open(CONFIG_PATH, "r") as f:
        return json.load(f)

def notify(message):
    """Send a system notification."""
    try:
        subprocess.Popen(['notify-send', 'Voice Assistant', message],
                         stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    except FileNotFoundError:
        pass # If notify-send is not installed, fail silently
    print(f"[Notifier] {message}")

def launch_apps(apps):
    """Launch the applications listed in the config asynchronously."""
    for app in apps:
        print(f"[Launcher] Starting: {app}")
        subprocess.Popen(shlex.split(app),
                         stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                         stdin=subprocess.DEVNULL)
        time.sleep(0.5)

def clean_text(text):
    """Remove apostrophes or extra spaces for comparison."""
    text = text.lower().replace("'", "").strip()
    return " ".join(text.split())

def process_command(recognized_text, config_data):
    """Check if the recognized text triggers any command."""
    clean_recognized = clean_text(recognized_text)
    
    for command in config_data.get("commands", []):
        for phrase in command.get("phrases", []):
            clean_phrase = clean_text(phrase)
            if clean_phrase in clean_recognized:
                notify(f"Triggered command: '{phrase}'")
                launch_apps(command.get("apps", []))
                return True
    return False

def main():
    if not os.path.exists(MODEL_PATH):
        print(f"Model not found in '{MODEL_PATH}'. Please run ./setup.sh first.")
        sys.exit(1)

    config_data = load_config()
    
    # Initialize Vosk Model
    print("Loading Vosk model (this might take a few seconds)...")
    try:
        model = Model(MODEL_PATH)
    except Exception as e:
        print(f"Failed to load Vosk model: {e}")
        sys.exit(1)
    
    try:
         device_info = sd.query_devices(kind='input')
         samplerate = int(device_info['default_samplerate'])
    except Exception as e:
         print(f"Error querying audio devices: {e}")
         print("Is an input audio device like a microphone connected?")
         sys.exit(1)
    
    print("\n------------------------------------------------------")
    print("Voice Assistant is ALIVE and LISTENING in the background")
    print("Waiting for trigger phrases like: 'wake up daddys home'")
    print("------------------------------------------------------\n")
    
    try:
        device = config_data.get("device", None)
        with sd.RawInputStream(samplerate=samplerate, blocksize=8000, device=device,
                               dtype='int16', channels=1, callback=callback):
            rec = KaldiRecognizer(model, samplerate)
            
            while True:
                data = q.get()
                if rec.AcceptWaveform(data):
                    res = json.loads(rec.Result())
                    text = res.get("text", "")
                    if text:
                        print(f"Recognized: {text}")
                        process_command(text, config_data)
                else:
                    # Partial matching can be captured with rec.PartialResult()
                    pass
                    
    except KeyboardInterrupt:
        print("\nStopping Voice Assistant.")
    except Exception as e:
        print(f"\nError encountered in audio stream: {e}")
        sys.exit(1)

if __name__ == "__main__":
    main()
