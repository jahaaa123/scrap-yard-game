# Rustbelt Auto Salvage

A first playable top-down pixel-art vehicle salvage yard simulator. The game and simulation are written in Rust using Bevy 0.18; Vite is the web development server and build tool.

## Requirements

- Rust stable + Cargo
- `wasm32-unknown-unknown` target
- `wasm-pack`
- Node.js 20.19+ or 22.12+ and npm

## First-time setup

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-pack --locked
npm install
```

## Run in the browser

```bash
npm run dev
```

Open port **5173** in Codespaces.

The dev command builds the Rust game into WebAssembly first, then starts Vite. Changes to the JavaScript shell and web files use Vite's normal development workflow. After changing Rust code, stop and rerun `npm run dev` to rebuild the WASM module.

## Build for the web

```bash
npm run build
npm run preview
```

The production output is written to `dist/`. GitHub Actions builds and deploys the web version to GitHub Pages.

## Native desktop (Vulkan)

```bash
WGPU_BACKEND=vulkan cargo run --release
```

The native build uses wgpu's Vulkan backend when the machine has Vulkan drivers. Browsers cannot access Vulkan directly, so the browser build uses WebGPU through wgpu and WebAssembly.

## Controls

| Input | Action |
|---|---|
| WASD / arrows | Move forklift |
| Mouse click | Select a vehicle |
| E | Inspect |
| R | Strip reusable parts (inspect first) |
| F | Restore an intact damaged vehicle ($300) |
| V | Sell an inspected intact vehicle |
| C | Crush a stripped vehicle shell |
| X | Sell stored salvage |
| B | Buy auction salvage ($450) |
| Shift | Move faster |

## Included gameplay

- Pixel-art yard with workshop, inspection office, material piles, parking bays and crusher.
- Eight starting vehicles using clean and abandoned art from the supplied vehicle ZIP.
- Inspection, condition/value, stripping, restoration, whole-vehicle sale, crushing and material sale.
- Purchase additional auction sedans.
- Move the forklift around the yard.

This is a basic playable foundation, not a finished management simulator. Planned next milestones include vehicle delivery, better yard machinery, collisions/pathing, deeper dismantling, upgrades, employees and save data.

## Vehicle art credit

Vehicle sprites are cropped from the user-supplied **TopDown Vehicles v1.17** pack by **MinZiin_**. The supplied ZIP readme identifies the licence as **Creative Commons Attribution 4.0 International (CC BY 4.0)**. The original ZIP is not redistributed. See [ATTRIBUTION.md](ATTRIBUTION.md).
