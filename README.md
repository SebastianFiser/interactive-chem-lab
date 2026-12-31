# Interactive Chemistry Lab

build molecules, view them in 3D, end explore electron orbitals with your mouse, or hand in front of your webcam. Written in rust with macroquad.

## Features
- molecule editor -> drag elementss from the table, add bonds, auto-hydrogen, undo, save and load

- 3D preview -> VSEPR-based geometry, double and triple bonds, orbit camera

- Orbital cloud: hudrogen orbitals from 1s to 4f, with cutawaz view

- electron density -> load .cube files, view them as 2D slices or 3D cloud

- hand controls -> pinch to click and drag (Python + MediaPipe)

## Download

get the latest build from releases, unpack and run within the folder

- Linux (glibc 2.39 or newer): ./chem_lab
- Windows: chem_lab.exe

## Build from source
´´´
    cd chem_lab
    cargo run --release
´´´

## Hand Control
needs Python3 and a webcam
´´´
    cd hand
    python3 -m venv .venv
    .venv/bin/pip install mediapipe opencv-python
´´´
set CHEM_NO_TRACKER = 1 to run withouth it

## Controls
|---|---|
|Key|Action|
|Ctrl + S / ctrl + O | Save / load molecule |
|Ctrl + Z | Undo|
|F1|Density slice (Up/down: Layer)|
|F2|Orbital_cloud|
|1-7|Choose orbital (Cloud) |
|C|Cutaway (cloud)|
|Space|Auto rotate (cloud)|
|Up/Down| Brightness (cloud)|
|Mouse drag/ whell|Rotate / zoom|
|R| Auto rotate (editor)|