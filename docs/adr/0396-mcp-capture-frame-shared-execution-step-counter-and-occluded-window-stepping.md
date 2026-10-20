---
id: 0396
title: MCP capture_frame shared execution, step counter, and occluded window stepping
status: accepted
date: 2026-10-20
supersedes: [0393]
superseded_by: []
principles: [0082, 0090, 0091, 0092, 0094, 0095]
tags: [mcp, capture, png, image, readback, webgpu, occluded, cli]
---

# MCP capture_frame shared execution, step counter, and occluded window stepping

## Context

[ADR-0393](0393-mcp-capture-frame-image-tool-with-non-blocking-readback.md) introduced the `capture_frame` MCP tool with bounded `max_dimension` (`128..=1024`) and non-blocking GPU readback. However, operating `capture_frame` across the console, CLI, and covered desktop windows exposed four gaps that ADR-0393 left undecided or incomplete:

1. **On-air slot capture policy:** ADR-0393 did not state whether per-slot MCP write policies (`On`, `Auto`, `Off`) gate `capture_frame` when `target: "slot"` names an on-air slot.
2. **Frame identification in the reply text:** The reply text (`captured program frame (512x288)`) carried dimensions and target name, but no frame or step counter. A caller taking two captures could not tell from the text whether the simulation had stepped between them or which point in the session timeline the image came from.
3. **Occluded window behavior and event-loop spin:** On macOS and other window systems, when the console window is covered by another window (such as the editor or terminal running the MCP client), `surface.get_current_texture()` returns `CurrentSurfaceTexture::Occluded`. In `redraw.rs`:
   - `Missed::Idle` and the `gfx.projector.is_none()` early return both called `gfx.window.request_redraw()` and updated `self.frame_drawn_at = Some(now)` at the top of `handle_redraw_requested`, causing the event loop to spin through the 4 ms guard without ever reaching `compose`.
   - Because `captures` were drained only after `get_current_texture()` succeeded, any `capture_frame` call while the window was covered timed out after 5 seconds (`CAPTURE_REPLY`), and completed shader builds waiting on `begin_frame` never swapped in until the window was uncovered.
4. **CLI `--mcp` timeout and duplicated capture code:** `capture_frame` was registered on every MCP server instance (including `karakuri-cli --mcp`), but `Live::frame` in `karakuri-cli` never drained `mcp.captures()`. Calling `capture_frame` against `karakuri-cli --mcp` always timed out after 5 seconds.

## Decision

This record supersedes [ADR-0393](0393-mcp-capture-frame-image-tool-with-non-blocking-readback.md), retaining its bounded resolution (`max_dimension` in `128..=1024`, default `512`), single-encoder pass recording, and asynchronous readback/PNG encoding while settling the four points above:

1. **On-Air Slots May Be Captured (P-0082):**
   - `capture_frame` is a non-destructive read ([Principle 0082](../principles/0082-looking-never-writes-back.md)). It reads a slot's linear HDR texture view through the tone-mapping pass without mutating slot state, parameters, or residency.
   - Therefore, per-slot MCP write policies (`On`, `Auto`, `Off`) and console bay gates do not gate `capture_frame`. Both `"program"` and any allocated `"slot"` (whether on-air or off-air) may be captured at any time.

2. **Reply Text Names the Session Step Counter (`Oscillator::steps_taken`) (P-0092, P-0095):**
   - Every `capture_frame` reply text includes the cumulative session step count from `deck.signals().oscillator().steps_taken()`:
     `captured <target> frame at step <steps_taken> (<width>x<height>)`
     (for example, `captured program frame at step 42 (512x288)` or `captured deck slot 0 frame at step 42 (512x288)`).
   - `Oscillator::steps_taken()` is the integer step counter accumulated by `Signals::advance` from the frame's `steps`—the exact quantity recorded in `Record::Tick { steps }` ([Principle 0092](../principles/0092-the-same-inputs-produce-the-same-frame.md)).
   - Using `deck.signals().oscillator().steps_taken()` rather than `Set::steps_taken()` ensures that `"program"` (which composites multiple slots and has no single `Set`) and `"slot"` captures taken on the same frame report the same monotonic session step counter, whereas `Set::steps_taken()` resets when a slot swaps and varies per slot under transport sync or overload gating.

3. **Occluded Windows Step and Capture on Demand Without Spinning (P-0091, P-0094):**
   - When `surface.get_current_texture()` returns `Occluded` (`Missed::Idle`), the window does **not** request another redraw on its own, eliminating the occluded CPU spin.
   - Pending `capture_frame` requests are drained before `surface.get_current_texture()`.
   - A pure decision function `run_frame_without_surface(projector_open, capture_pending)` governs whether `handle_redraw_requested` proceeds when no window surface texture is acquired. When either a projector window is open or a capture request is pending, the frame proceeds with `frame = None`: the deck steps once, swaps in any completed candidate builds (`staging`), composites into the HDR target, runs the master chain, records the capture pass and buffer copy, and skips only the window surface pass and present.
   - While the window is occluded and `--mcp` is active, the `SERVED` timer (100 ms) wakes the event loop, drains MCP requests, and requests a redraw so a pending `capture_frame` is answered within at most one `SERVED` tick (~100 ms) without spinning when idle.

4. **Single Shared Capture Implementation Across Desktop, CLI, and Browser (P-0090):**
   - `Present` stores and exposes its target `surface_format()`.
   - `CaptureTarget`, `CapturedImage`, `CaptureNews`, `CaptureReply`, `CaptureRequest`, `CaptureDraw`, `CaptureJob`, `prepare_captures`, `render_captures`, and `dispatch_capture_jobs` live in a single shared implementation in `karakuri_environment::render` (re-exported by `karakuri_mcp`).
   - For `CaptureTarget::Slot(slot)`, `prepare_captures` obtains `deck.slot_view(DeckSlot(slot as u8))` and creates the transient tone-mapping bind group via `present.create_bind_group_for(device, view)`.
   - Both `karakuri` (`App::handle_redraw_requested`) and `karakuri-cli` (`Live::frame`) drain `mcp.captures()` and run the shared capture pipeline.

## Rejected Alternatives

- **Returning a Cached Last-Drawn Frame When Occluded:**
  Rejected because a procedure written and swapped while the window is covered would not appear in the cached image; the caller would inspect stale pixels from before its edit.
- **Refusing `capture_frame` When the Window Is Occluded:**
  Rejected because MCP clients (IDE agents, terminal scripts) routinely cover the Karakuri window while pair-programming.
- **Using `Set::steps_taken()` as the Capture Counter:**
  Rejected because Program output is a composite of up to four slots and the master chain rather than a single `Set`, and per-slot `Set::steps_taken()` resets on hot-swap.
- **Duplicating Capture Pass Code in `karakuri` and `karakuri-cli`:**
  Rejected because `karakuri-environment` already sits above `karakuri-engine` and below both binaries.
