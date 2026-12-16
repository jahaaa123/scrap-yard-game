# Highway Run

A fast top-down highway traffic-dodging game written in Rust with Bevy 0.18. It uses the vehicle atlas imported from the user's TopDown Vehicles v1.17 ZIP.

## Run in GitHub Codespaces

Requirements: Rust stable, the `wasm32-unknown-unknown` target, `wasm-pack`, Node.js 20.19+ or 22.12+, and npm.

One-time setup:

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-pack --locked
npm install
```

Start the browser game:

```bash
npm run dev
```

Open port **5173** in Codespaces.

## Controls

- **A / D** or **Left / Right arrows**: steer.
- **R**: restart after a crash.
- Dodge traffic and survive as long as possible.
- Close passes give bonus points.

## Gameplay

- Endless scrolling multi-lane highway.
- Player car and six traffic vehicle types from the supplied vehicle atlas: sedan, pickup, medium truck, SUV, sports car and box truck.
- Traffic spawns with lane spacing and varied speeds.
- Collision detection, score, best score, near-miss bonuses and gradually increasing speed.
- Recycled lane markings and roadside markers keep the scene light on allocations and entity churn.

## Technology

- Rust + Bevy 0.18 for gameplay, ECS and rendering.
- Native desktop uses wgpu's Vulkan backend when Vulkan drivers are available.
- Browser uses WebGPU through wgpu + WebAssembly. Web browsers do not expose Vulkan directly.
- Vite + npm provide the web development server.

Native desktop:

```bash
WGPU_BACKEND=vulkan cargo run --release
```

Production web build:

```bash
npm run build
npm run preview
```

## Vehicle asset attribution

Vehicle sprites are cropped from the user-supplied **TopDown Vehicles v1.17** pack by **MinZiin_**. The supplied ZIP readme identifies the licence as **Creative Commons Attribution 4.0 International (CC BY 4.0)**. See [ATTRIBUTION.md](ATTRIBUTION.md).
