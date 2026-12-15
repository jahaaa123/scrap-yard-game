# Rustbelt Auto Salvage

A first playable slice of a top-down pixel-art scrapyard simulator, written in Rust with Bevy and wgpu.

## Play

- Browser: after the GitHub Pages workflow succeeds, open https://jahaaa123.github.io/scrap-yard-game/
- Native desktop: install stable Rust and run `WGPU_BACKEND=vulkan cargo run --release`.
- Local browser: `rustup target add wasm32-unknown-unknown`, `cargo install trunk`, then `trunk serve`.

The browser build uses WebGPU through WebAssembly. Browsers cannot call Vulkan directly; native desktop builds use wgpu's Vulkan backend when available.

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

This is a basic playable foundation, not a finished management simulator. Next milestones: vehicle delivery, better yard machinery, collisions/pathing, deeper dismantling, upgrades, employees and save data.

## Vehicle art credit

Vehicle sprites are cropped from the user-supplied **TopDown Vehicles v1.17** pack by **MinZiin_**. The ZIP readme identifies the licence as **Creative Commons Attribution 4.0 International (CC BY 4.0)**. The original ZIP is not redistributed. See [ATTRIBUTION.md](ATTRIBUTION.md).
