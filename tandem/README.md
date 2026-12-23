# Hollow Hours on Tandem OS

The whole game, unchanged, running on [Tandem OS](https://github.com/tandemos/tandem-os) in 3D.

The game is built for WebAssembly (`wasm32-wasip1`). Tandem gets what it needs to run it:

- **WASI** (files, clock, random, args, env) over Tandem's own file system
- **OpenGL ES 2 / WebGL 1**, drawn by the processor, with its own **GLSL ES compiler**
- **the miniquad host**: window, frame loop, mouse and keyboard

Tested on Tandem OS 1.1.16 (UEFI x86-64, in QEMU): the launcher, the changelog
screen and the 3D title scene run, and keys and clicks reach the game.

Not there yet: sound, network for apps, threads (background jobs run inline).

## Try it

```bash
git clone https://github.com/tandemos/tandem-os && cd tandem-os
git am /path/to/hollow-hours/tandem/patches/*.patch
tools/hollow_build.sh /path/to/hollow-hours   # builds apps/hollow/app.wasm
./build.sh && ./run.sh --uefi
```

Then open **Hollow Hours** from the dock. The first frame loads for a while.

The patches apply on Tandem OS 1.1.16 (commit 5166497).
