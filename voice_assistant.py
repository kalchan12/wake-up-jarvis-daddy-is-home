#!/usr/bin/env python3
import logging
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
    logging.error("Dependencies missing. Please run ./setup.sh and source venv/bin/activate.")
    sys.exit(1)

CONFIG_PATH = "config.json"
MODEL_PATH = "model"

q = queue.Queue()

def callback(indata, frames, time, status):
    if status:
        logging.warning("Audio status: %s", status)
    q.put(bytes(indata))

def load_config():
    if not os.path.exists(CONFIG_PATH):
        logging.error("%s not found.", CONFIG_PATH)
        sys.exit(1)
    with open(CONFIG_PATH, "r") as f:
        return json.load(f)

def notify(message):
    try:
        subprocess.Popen(['notify-send', 'Voice Assistant', message],
                         stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    except FileNotFoundError:
        pass
    logging.info("Notification: %s", message)

def launch_apps(apps):
    for app in apps:
        logging.info("Starting: %s", app)
        subprocess.Popen(shlex.split(app),
                         stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                         stdin=subprocess.DEVNULL)
        time.sleep(0.5)

def clean_text(text):
    text = text.lower().replace("'", "").strip()
    return " ".join(text.split())

def process_command(recognized_text, config_data):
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
    logging.basicConfig(
        level=logging.INFO,
        format="[%(levelname)s] %(message)s",
    )

    if not os.path.exists(MODEL_PATH):
        logging.error("Model not found in '%s'. Please run ./setup.sh first.", MODEL_PATH)
        sys.exit(1)

    config_data = load_config()

    logging.info("Loading Vosk model (this might take a few seconds)...")
    try:
        model = Model(MODEL_PATH)
    except Exception as e:
        logging.error("Failed to load Vosk model: %s", e)
        sys.exit(1)

    try:
         device_info = sd.query_devices(kind='input')
         samplerate = int(device_info['default_samplerate'])
    except Exception as e:
         logging.error("Error querying audio devices: %s", e)
         logging.error("Is an input audio device like a microphone connected?")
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
                        logging.info("Recognized: %s", text)
                        process_command(text, config_data)
                else:
                    pass

    except KeyboardInterrupt:
        logging.info("Stopping Voice Assistant.")
    except Exception as e:
        logging.error("Error encountered in audio stream: %s", e)
        sys.exit(1)

if __name__ == "__main__":
    main()
