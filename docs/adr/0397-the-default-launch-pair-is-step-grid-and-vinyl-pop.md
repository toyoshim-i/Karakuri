---
id: 0397
title: The default launch pair is step_grid and vinyl_pop
status: accepted
date: 2026-11-14
supersedes: [0271]
superseded_by: []
principles: [0064, 0091, 0092]
tags: [panel, cli, web, examples, presets, demo]
---

# The default launch pair is step_grid and vinyl_pop

## Context

[ADR-0271](0271-the-panel-opens-on-the-demo-rather-than-on-the-reference-workloads-pair.md) decoupled the startup scene from the workspace reference workload (`examples/drift_cloud.kset`, [ADR-0270](0270-the-reference-workload-is-a-named-set-rather-than-whatever-the-default-pair-is.md)) and opened `karakuri`, `karakuri-web`, and no-argument `karakuri-cli` runs on `examples/coil_vortex.kir` + `examples/star_flares.kir` (`10,240` elements).

Because the console loads its startup pair into all four slots (`Decks A–D`) on desktop and web, the default pair sets both the first visual impression and the baseline multi-slot GPU cost:

1. **Multi-slot fill and OIT overhead:** `star_flares.kir` rasterizes `10,240` overlapping billboards per active slot with heavy additive overdraw (~`4.3 ms` across four slots on reference hardware), leaving tighter headroom when multiple channels are brought on air simultaneously.
2. **Visual variety across slots:** Although `coil_vortex` varies particle seeds per slot, four channels of additive point-sprite coils read primarily as glowing particle clouds rather than distinct graphic layers when mixed with `over`, `add`, `max`, or wipes.

## Decision

This record supersedes [ADR-0271](0271-the-panel-opens-on-the-demo-rather-than-on-the-reference-workloads-pair.md) as to which pair opens by default, while retaining ADR-0271's architectural structure (`Sources::under` returning two `.kir` paths rather than a `.kset`, and `examples/drift_cloud.kset` remaining the sole reference workload):

1. **Default Pair (`step_grid.kir` + `vinyl_pop.kir`):**
   - `Sources::under` in `crates/karakuri/src/launch.rs` (shared with `crates/karakuri-web`) and the no-argument fallback in `crates/karakuri-cli/src/args/validate.rs` open on `examples/step_grid.kir` and `examples/vinyl_pop.kir` — the two parts named by `examples/vinyl_pop.kset`.
2. **Minimal Multi-Deck GPU Footprint:**
   - `vinyl_pop.kir` is a fullscreen `kind L4` 2D signed-distance-field renderer (`3` vertices, single-pass fragment evaluation with `O(1)` polar and half-plane symmetry folding, zero depth buffer, and zero OIT targets).
   - `step_grid.kir` is closed-form (`NoPrimingNeeded`) and runs at a minimal element count (`2,048` bare, `256` in `vinyl_pop.kset`).
   - Evaluating `point_coord` without reading `ray` preserves automatic WebXR `Wall`, `Dome`, and `Kaleidosky` stereo projection support ([ADR-0388](0388-built-in-vr-projection-modes-and-celestial-dome-specification.md)).
3. **Multi-Slot Compositing and Per-Deck Identity:**
   - `vinyl_pop.kir` emits zero alpha on empty background regions and crisp sticker-bordered coverage on graphic shapes, allowing multiple slots to layer cleanly across `add`, `over`, `max`, and wipes.
   - Reading per-slot `seed_salt` via `hash3` gives Decks A–D distinct split-complementary gouache color triads, figure-8 platter sway phases, and mirrored tonearm orientations out of the box.

## Alternatives Rejected

- **Use a 3D polygon vertex-art preset (`origami_bloom.kset`) as the startup default:** `origami_bloom.kir` + `origami_glaze.kir` (`8,640` vertices, `blend opaque`) is kept in `examples/` as a lightweight 3D geometric preset, but a 2D vector motion-graphics turntable with liquid metaballs and halftone ribbons contrasts more strongly with the library's existing 3D particle and polygon presets while eliminating geometry rasterization and depth attachments altogether.
- **Keep `coil_vortex.kir` + `star_flares.kir` as default:** Retained in `examples/star_vortex.kset` and in historical cost harnesses (`frame_cost.rs`, `master_cost.rs`), where prior ADR figures are anchored to it.

## Consequences

- `Sources::under`, `karakuri-cli` no-argument validation and `--help`, `docs/manual.md`, and `docs/manual/console.html` name `step_grid.kir` + `vinyl_pop.kir`.
- `examples/drift_cloud.kset` remains the workspace reference workload (`docs/contributing.md` §1, ADR-0270), and `star_vortex.kset` remains available in the preset library.
