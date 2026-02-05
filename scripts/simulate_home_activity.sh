#!/usr/bin/env bash
# Simple simulator: create/modify files under Downloads/Descargas to trigger detector
set -euo pipefail
# Force simulation into /home/david/Descargas as requested
DIR="/home/david/Descargas/test_ransom_sim"
mkdir -p "$DIR"
mkdir -p "$DIR"
# create a burst of modifications
for i in {1..6}; do
  FILE="$DIR/file_$i.txt"
  # Start a background writer that keeps the file descriptor open for a short time
  bash -c "exec 3>\"$FILE\"; echo \"open $(date --iso-8601=seconds)\" >&3; sleep 8" &
  # Slight delay to generate modify events
  sleep 0.5
done
# touch a few more files slowly
sleep 1
for i in {7..9}; do
  FILE="$DIR/file_$i.txt"
  bash -c "exec 3>\"$FILE\"; echo \"open $(date --iso-8601=seconds)\" >&3; sleep 4" &
  sleep 2
done

echo "Simulation done: $DIR"
