#!/bin/bash
set -e

echo "Installing system dependencies..."
# Update might fail or need sudo password. Using -y helps to automate.
sudo apt-get update || true
sudo apt-get install -y python3-pip python3-venv portaudio19-dev libnotify-bin unzip wget python3-dev

echo "Setting up Virtual Environment..."
if [ ! -d "venv" ]; then
    python3 -m venv venv
fi
source venv/bin/activate

echo "Installing Python dependencies..."
pip install -U pip
pip install -r requirements.txt

echo "Downloading Vosk model (English Small)..."
MODEL_URL="https://alphacephei.com/vosk/models/vosk-model-small-en-us-0.15.zip"
MODEL_DIR="model"

if [ ! -d "$MODEL_DIR" ]; then
    wget $MODEL_URL -O model.zip
    unzip model.zip
    mv vosk-model-small-en-us-0.15 $MODEL_DIR
    rm model.zip
    echo "Model downloaded and extracted to $MODEL_DIR"
else
    echo "Vosk model already exists."
fi

echo ""
echo "Setup complete! To run the voice assistant, use:"
echo "source venv/bin/activate && python3 voice_assistant.py"
