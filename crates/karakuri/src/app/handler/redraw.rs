//! Redraw rendering pass and frame composition.

use std::time::Duration;
use web_time::Instant;

use winit::event_loop::ActiveEventLoop;

use karakuri_console::egui_wgpu;
use karakuri_console::view::{self, Sequenced};
use karakuri_engine::{compose, Committed, Sink, Skip};
use karakuri_store::record::Record;

use super::super::*;
use crate::CANVAS;

impl App {
    pub(crate) fn handle_redraw_requested(&mut self, event_loop: &ActiveEventLoop) {
        let Some(gfx) = self.gfx.as_mut() else {
            return;
        };
        let now = Instant::now();
        if gfx.recorder_sink.is_some() && !self.recorder_ready {
            let _ = self.clock.steps(now);
            gfx.window.request_redraw();
            return;
        }
        if let Some(last) = self.frame_drawn_at {
            if gfx.recorder_sink.is_none() && now.duration_since(last) < Duration::from_millis(4) {
                gfx.window.request_redraw();
                return;
            }
        }

        #[cfg(target_arch = "wasm32")]
        {
            static GPU_FRAME_COUNT: std::sync::atomic::AtomicU64 =
                std::sync::atomic::AtomicU64::new(0);
            let count = GPU_FRAME_COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if count % 120 == 1 {
                println!("Karakuri WebGPU frame {count} rendered");
            }
        }

        // Capture frame start clock to compute total frame period including swapchain wait ([`Cost::period`]).
        let period = self.costs.tick(now);
        // Process client model requests and save completions before window operations so faulted windows still respond.
        self.keeping.requests(&mut gfx.engine, &self.store);
        // Drain operations requested by external models before swapchain operations ([`App::operated`]).
        App::operated(
            gfx,
            event_loop,
            self.started,
            &mut self.readout,
            &mut self.recording,
            &mut self.keeping,
            &self.store,
            &mut self.egui_due,
            &mut self.costs,
        );
        // Drain incoming control surface / MIDI operations before swapchain operations ([`App::mapped`]).
        App::mapped(
            gfx,
            self.started,
            &mut self.readout,
            &mut self.recording,
            &self.hover,
            &learned_map(&self.store),
            &mut self.egui_due,
            &mut self.costs,
        );
        // Drain both save and kept procedure channels using bitwise OR to avoid short-circuiting.
        if self.keeping.finished_saves() | self.keeping.finished_keeps() {
            let running = aimed_set(gfx, &self.readout.view);
            // Re-read library directory only on the frame a new Set or procedure was saved (P-0091).
            println!(
                "{}",
                listing(
                    &mut self.readout.view,
                    &self.store,
                    self.presets.as_ref(),
                    self.folder.as_deref(),
                    running.as_deref(),
                )
            );
        }
        // Drain recording start/stop results and update recording pill status for this frame.
        self.recording.finished();
        // Drain pending frame capture requests before surface acquisition so occluded windows
        // still step the deck, swap completed builds, and render the requested capture (ADR-0396).
        let captures: Vec<karakuri_mcp::CaptureRequest> = self
            .keeping
            .mcp
            .as_ref()
            .map(|m| m.captures().collect())
            .unwrap_or_default();
        let waited = Instant::now();
        let acquired = gfx.surface.get_current_texture();
        let waited = waited.elapsed();
        let frame = if let Some(missed) = missed(&acquired) {
            match missed {
                Missed::Remake => {
                    gfx.surface.configure(&gfx.gpu.device, &gfx.config);
                    self.costs.owes();
                    gfx.window.request_redraw();
                }
                Missed::Again => {
                    self.costs.owes();
                    gfx.window.request_redraw();
                }
                Missed::Idle => {}
                Missed::Fault => {
                    if !self.faulted {
                        self.faulted = true;
                        println!(
                            "the surface raised a validation error acquiring a frame — \
                                     the window has stopped drawing"
                        );
                    }
                }
            }
            if !run_frame_without_surface(gfx.projector.is_some(), !captures.is_empty()) {
                return;
            }
            None
        } else {
            self.faulted = false;
            match acquired {
                wgpu::CurrentSurfaceTexture::Success(frame)
                | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => Some(frame),
                _ => {
                    if !run_frame_without_surface(gfx.projector.is_some(), !captures.is_empty()) {
                        return;
                    }
                    None
                }
            }
        };
        self.frame_drawn_at = Some(now);

        let mut cost = Cost {
            wait: waited,
            period,
            ..Cost::default()
        };

        // Update sink placement and texture sizes before egui rendering and frame composition.
        self.readout.panel.solve();

        // Layout Program bay cells and canvas dimensions against the largest enabled output ([`CANVAS`]).
        // Emits `Change::Rearranged` to signal whether geometry changed.
        self.readout.view.canvas = CANVAS;
        let moved = view::rearrange(&mut self.readout.panel, self.readout.view.canvas);
        App::wants(
            gfx,
            &mut self.egui_due,
            &mut self.costs,
            Change::Rearranged { moved }.repaint(),
        );

        let scale = self.scale as f32;
        // Read projector size before borrowing engine in aim call.
        let projector = gfx.projector.as_ref().map(|p| p.size);
        let recorder_res = gfx.recorder_sink.as_ref().map(|r| r.size());
        let selected_res = recorder_res.or_else(|| {
            (!self.readout.view.vr_mode)
                .then(|| self.readout.view.selected_resolution())
                .flatten()
        });
        let stereo_eye = self.stereo_matrices.and(self.stereo_eye_size);
        let (picture, previews) = gfx.engine.aim(
            &gfx.gpu,
            &mut gfx.renderer,
            self.readout.panel.layout(),
            scale,
            selected_res,
            stereo_eye,
        );
        // Update projector chip readout state for current frame.
        self.readout.view.projector = projector.is_some();
        if let Some((available, name, on)) = self.custom_plugin {
            self.readout.view.plugin_available = available;
            self.readout.view.plugin_name = name;
            self.readout.view.plugin = on;
        } else {
            self.readout.view.plugin = gfx.plugin.is_some();
            self.readout.view.plugin_available =
                crate::app::operations::is_plugin_available(gfx, 0);
            self.readout.view.plugin_name = gfx.plugin_name;
        }
        self.readout.view.picture = picture;
        self.readout.view.previews = previews;

        // Apply manual un-gating request from UI (P-0100).
        if let Some(slot) = self.readout.view.ungate_requested.take() {
            gfx.engine
                .deck
                .set_overloaded(karakuri_engine::DeckSlot(slot as u8), false);
        }

        // Automatic watchdog gating if frame period overruns frame budget.
        // Suppress gating during offscreen video capture so high-res (2K/4K) renders never freeze slots.
        if gfx.recorder_sink.is_some() {
            gfx.engine.deck.grant_watchdog_grace(Duration::from_secs(5));
        } else if let Some(gated) = gfx.engine.deck.watchdog_gate() {
            eprintln!("Deck slot {gated} automatically gated due to frame period overrun");
        }

        // Determine whether each deck displays live or held material following watchdog stops (ADR-0269, ADR-0316).
        self.readout.view.overloaded = stopped_slots(&gfx.engine.deck);

        // Query transport row metrics once per frame to coordinate frame-rate reporting and redraw scheduling.
        let live = live(&self.readout.view);
        // Measure frame step count once from real time after all early-exit points, advancing deck clock (ADR-0078, P-0092).
        // During offscreen video capture, step deterministically by 1 frame (1/60s) regardless of real-time GPU frame duration.
        let steps = if gfx.recorder_sink.is_some() {
            let _ = self.clock.steps(Instant::now());
            1
        } else {
            self.clock.steps(Instant::now())
        };
        // Sample audio room tempo correction before transport readouts are updated (`measure_audio`).
        measure_audio(
            &mut gfx.audio,
            &mut gfx.engine.deck,
            self.clock.interval(),
            steps,
            self.recording.recorder(),
        );
        // Poll sequencer lanes on render thread against accumulated beats, emitting live-only operations (ADR-0227, ADR-0322, P-0092).
        let beats = gfx.engine.deck.signals().oscillator().beats();
        let step = self
            .readout
            .playhead
            .advance(self.readout.sequencer.pattern(), beats);
        if let Some(step) = step {
            // Emit lane operations sequentially through `App::performed` without allocating on the frame path (ADR-0222).
            for lane in 0..self.readout.sequencer.pattern().lanes().len() {
                let pattern = self.readout.sequencer.pattern();
                let Some(at) = pattern.lanes().get(lane) else {
                    continue;
                };
                if at.muted() {
                    continue;
                }
                let operation = at.operation_at(step, pattern.mode());
                let acted = Acted::Emitted(Some(operation));
                App::performed(
                    gfx,
                    self.started,
                    &mut self.readout,
                    self.recording.recorder(),
                    &acted,
                    // Frame is already active; omit duplicate repaint.
                    Repaint::Never,
                );
            }
        }
        // Clone sequencer pattern state and current step for bay rendering (ADR-0156).
        self.readout.view.sequencer = Some(Sequenced {
            pattern: self.readout.sequencer.pattern().clone(),
            bank: self.readout.sequencer.armed(),
            step: self.readout.playhead.at(),
        });
        // Rebuild active deck's aim ID for Library history scope selection (ADR-0304, ADR-0308).
        self.readout.view.aimed = aimed_set(gfx, &self.readout.view);
        self.readout.view.transport = transport(
            &gfx.engine.deck,
            &self.costs,
            gfx.budget_ms,
            live,
            self.readout.health,
            // Read active session recorder status alongside current frame to avoid stale channel state.
            self.recording.rec(),
        );
        // Update look controls and audio tempo octave readouts against the committed frame.
        self.readout.view.tracker = Some(tracking(
            gfx.audio.as_ref(),
            gfx.engine.deck.signals().oscillator().bpm(),
        ));
        self.readout.view.look = Some(look(&gfx.engine.look));
        // Update Master bay output level and look parameters in a single pass (ADR-0224).
        self.readout.view.master_out = Some(gfx.engine.deck.out());
        {
            let Engine {
                chain_swap,
                present,
                ..
            } = &mut gfx.engine;
            chain_swap.begin_frame(present, &gfx.gpu.device, &gfx.gpu.queue);
            for event in chain_swap.events() {
                eprintln!("{event}");
            }
        }
        self.readout.view.master_chain = Some(chain_view(
            &gfx.engine.present,
            &self.readout.view.chain_add.clone(),
        ));
        self.readout.view.master_chain_building = gfx.engine.chain_swap.building().is_some();
        if self.readout.view.master_chain_building {
            gfx.window.request_redraw();
        }
        // Read open model classes directly from the handle shared with the MCP server.
        self.readout.view.opening = self.readout.opening.read();
        // Populate mixer strip state from deck slots for this frame (see `mixer`).
        mixer(
            &gfx.engine.deck,
            &gfx.material,
            &mut self.readout.view.mixer,
        );
        for i in 0..gfx.engine.deck.slot_count() {
            let in_mix = gfx.engine.deck.is_in_mix(EngineSlot(i as u8));
            self.readout.slot_policies.set_in_mix(i, in_mix);
        }
        self.last_mixer_revision = gfx.engine.deck.mixer_revision();

        // Update Staging lane verdicts and re-publish inspector panes when a Set lands.
        if staging(
            &mut gfx.engine.deck,
            &mut self.keeping,
            &gfx.engine.aimed,
            &mut self.readout.view.staging,
            &mut self.readout.health,
        ) {
            // Update risk badges with fresh candidate benchmarks when a Set swaps in (ADR-0356).
            self.readout.view.costs = costs(&gfx.engine.deck.govern());
            let targets = self.readout.view.pane_decks();
            inspector(
                &gfx.engine.deck,
                &gfx.material,
                &gfx.engine.aimed,
                targets,
                &mut self.readout.view.inspector,
            );
        }
        self.readout.view.sync_inspector_folded();

        // Publish unified animation clock for UI strip motion on this frame.
        self.readout.view.phase = view::Phase::since(self.started.elapsed());
        // Query pending animations from view to set deadline without masking idle costs (`Change::Animating`).
        App::wants(
            gfx,
            &mut self.egui_due,
            &mut self.costs,
            Change::Animating(self.readout.view.animating(self.readout.panel.layout())).repaint(),
        );
        // Track hover layer dwell deadline while pointer is resting.
        App::wants(
            gfx,
            &mut self.egui_due,
            &mut self.costs,
            Change::Tip(self.hover.owed(gfx.egui.egui_ctx(), self.started.elapsed())).repaint(),
        );

        // Process drag-and-dropped folders from egui input outside cost timers (ADR-0275).
        folder_over(&mut self.readout.view, &gfx.egui.egui_input().hovered_files);
        let dropped = std::mem::take(&mut gfx.egui.egui_input_mut().dropped_files);
        if !dropped.is_empty() {
            let paths: Vec<&std::path::Path> = dropped.iter().map(|file| file.path()).collect();
            if let Some(said) = folder_dropped(
                &mut self.readout.view,
                &mut self.folder,
                &self.store,
                self.presets.as_ref(),
                &paths,
            ) {
                println!("{said}");
            }
        }

        // Update MIDI hover tooltip from active map when pointer rests on a mapped control (ADR-0156, ADR-0335, ADR-0336).
        let hovering = gfx.egui.egui_ctx().clone();
        let assignment = self.hover.resting().and_then(|(p, _)| {
            let surface = gfx.midi.as_ref()?;
            let operation = asked_at(&self.readout.panel, &hovering, &self.readout.view, p)?;
            let target = target_of(&operation, &gfx.engine.deck).ok()?;
            surface.bound(&target)
        });
        self.hover.assign(assignment);
        let custom_hk = self.hover.resting().and_then(|(_, on)| {
            karakuri_console::hover::descriptor_at(on)
                .and_then(|d| d.operation_title)
                .and_then(|t| self.keymap.find_binding_by_title(t))
                .map(|b| b.legend.to_string())
        });
        self.hover.set_custom_hotkey(custom_hk);

        // -- the egui pass -------------------------------------
        let started = Instant::now();
        let (allocs, bytes) = counted();
        let mut input = gfx.egui.take_egui_input(&gfx.window);
        let ppp = gfx.egui.egui_ctx().pixels_per_point();
        let logical_w = gfx.config.width as f32 / ppp;
        let logical_h = gfx.config.height as f32 / ppp;
        input.screen_rect = Some(karakuri_console::egui::Rect::from_min_size(
            karakuri_console::egui::pos2(0.0, 0.0),
            karakuri_console::egui::vec2(logical_w, logical_h),
        ));
        let panel = &mut self.readout.panel;
        let view = &mut self.readout.view;
        view.sync_theme(gfx.egui.egui_ctx().system_theme());
        // Paint hover layer last so tooltips overlay all other panels and cards.
        let hover = &mut self.hover;
        let now = self.started.elapsed();
        let mut output = gfx.egui.egui_ctx().run_ui(input, |ui| {
            view.draw(ui, panel);
            hover.paint(ui, panel, view, now);
        });
        let primitives = gfx
            .egui
            .egui_ctx()
            .tessellate(output.shapes, output.pixels_per_point);
        cost.ui = started.elapsed();
        let (allocs2, bytes2) = counted();
        cost.allocs = allocs2 - allocs;
        cost.bytes = bytes2 - bytes;

        // Record repaint delay requested by egui for root viewport.
        let asked = Repaint::asked(
            output
                .viewport_output
                .get(&karakuri_console::egui::ViewportId::ROOT)
                .map_or(Duration::MAX, |v| v.repaint_delay),
        );

        gfx.egui
            .handle_platform_output(&gfx.window, output.platform_output);

        // Compose engine frame and UI panel within a single command encoder submission (ADR-0166).
        let screen = egui_wgpu::ScreenDescriptor {
            size_in_pixels: [gfx.config.width, gfx.config.height],
            pixels_per_point: output.pixels_per_point,
        };
        let view_target = frame.as_ref().map(|f| {
            f.texture
                .create_view(&wgpu::TextureViewDescriptor::default())
        });
        // Record engine completion at closure boundary to accurately measure engine vs UI cost.
        let mut panel_started = None;
        let mut submitting = None;
        let engine_started = Instant::now();
        // Borrow held store reference before borrowing gfx to resolve chain slot procedures.
        let held = &*self.held;
        let presets_dir = self.presets.as_ref().map(|p| p.dir.clone());
        let (composed, capture_jobs, recorder_drawn) = {
            let Gfx {
                window,
                gpu,
                renderer,
                engine,
                projector,
                plugin,
                cast_sink,
                pip_sink,
                recorder_sink,
                ..
            } = &mut *gfx;
            let gpu = &*gpu;
            let Engine {
                deck,
                present,
                picture,
                previews,
                slot_bind_groups,
                look,
                chain,
                chain_swap,
                ..
            } = engine;
            // Apply chain changes at frame boundary before encoding the mix pass (P-0094).
            chain_swap.begin_frame(present, &gpu.device, &gpu.queue);
            for event in chain_swap.events() {
                eprintln!("{event}");
            }
            // Apply chain changes only when structure moves, querying presets then store (ADR-0340, ADR-0354, P-0091).
            if present.chain_spec() != *chain {
                let resolve = |address: &str| {
                    karakuri_environment::mix::resolve_procedure(Some(held), address)
                        .or_else(|| {
                            let dir = presets_dir.as_ref()?;
                            let entries = karakuri_store::fs::read_dir(dir).ok()?;
                            for entry in entries.flatten() {
                                let path = entry.path();
                                if path.extension().and_then(|s| s.to_str()) == Some("kir") {
                                    if let Ok(src) = karakuri_store::fs::read_to_string(&path) {
                                        let name =
                                            path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
                                        if name == address
                                            || karakuri_environment::mix::shipped::address(&src)
                                                == address
                                        {
                                            let _ = held.put_artifact(src.as_bytes());
                                            return Some(src);
                                        }
                                    }
                                }
                            }
                            None
                        })
                        .or_else(|| {
                            let procedures = held.list_procedures().ok()?;
                            for entry in procedures {
                                if entry.name == address {
                                    if let Ok(bytes) = held.read_procedure(&entry.name) {
                                        if let Ok(src) = String::from_utf8(bytes) {
                                            let _ = held.put_artifact(src.as_bytes());
                                            return Some(src);
                                        }
                                    }
                                }
                                if let Ok(bytes) = held.read_procedure(&entry.name) {
                                    if let Ok(src) = String::from_utf8(bytes) {
                                        if karakuri_environment::mix::shipped::address(&src)
                                            == address
                                        {
                                            let _ = held.put_artifact(src.as_bytes());
                                            return Some(src);
                                        }
                                    }
                                }
                            }
                            None
                        })
                };
                if let Err(refusal) = karakuri_environment::mix::apply_chain(
                    chain_swap, present, &gpu.queue, chain, &resolve,
                ) {
                    eprintln!("{refusal} — the chain keeps what it had");
                }
                if chain_swap.building().is_some() {
                    window.request_redraw();
                }
            }
            let online: Vec<bool> = (0..present.chain_len())
                .map(|at| self.readout.view.is_master_online(at as u32))
                .collect();
            present.set_chain_online(&online);
            let textures_delta = &mut output.textures_delta;
            let cost = &mut cost;
            // Collect picture and active auxiliary sinks for `compose` (ADR-0171).
            let mut sinks_vec: Vec<&mut dyn Sink> = Vec::with_capacity(6);
            sinks_vec.push(picture);
            if let Some(p) = projector.as_mut() {
                sinks_vec.push(&mut p.sink);
            }
            if let Some(pip) = pip_sink.as_mut() {
                sinks_vec.push(pip);
            }
            if let Some(pl) = plugin.as_mut() {
                sinks_vec.push(pl);
            }
            if let Some(c) = cast_sink.as_mut() {
                sinks_vec.push(c);
            }
            let mut recorder_sink_idx = None;
            if let Some(r) = recorder_sink.as_mut() {
                recorder_sink_idx = Some(sinks_vec.len());
                sinks_vec.push(r);
            }
            let sinks: &mut [&mut dyn Sink] = &mut sinks_vec[..];
            let mut recorder_skipped = false;

            let (capture_draws, capture_jobs) = karakuri_environment::render::prepare_captures(
                captures,
                present,
                deck,
                &gpu.device,
            );

            let composed = compose(
                gpu,
                deck,
                present,
                sinks,
                &mut |at, skip| {
                    if Some(at) == recorder_sink_idx {
                        recorder_skipped = true;
                    }
                    if let Skip::Fault(why) = skip {
                        println!("a sink stopped taking frames: {why}");
                    }
                },
                |_| Committed { steps, look: *look },
                // -- the panel, into the frame's encoder ------
                |encoder| {
                    monitor(present, previews, slot_bind_groups, encoder);
                    karakuri_environment::render::render_captures(
                        encoder,
                        present,
                        &capture_draws,
                        &capture_jobs,
                    );
                    panel_started = Some(Instant::now());
                    // One id can carry several deltas in a frame: a
                    // font atlas that grew arrives as the whole image
                    // followed by its patches, and applying only the
                    // first would leave holes.
                    let uploading = Instant::now();
                    for (id, deltas) in &textures_delta.set {
                        for delta in deltas {
                            renderer.update_texture(&gpu.device, &gpu.queue, *id, delta);
                        }
                    }
                    cost.textures = uploading.elapsed();
                    let uploading = Instant::now();
                    let user = renderer.update_buffers(
                        &gpu.device,
                        &gpu.queue,
                        encoder,
                        &primitives,
                        &screen,
                    );
                    cost.buffers = uploading.elapsed();
                    let recording = Instant::now();
                    if let Some(view_target) = &view_target {
                        let pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                            label: Some("console"),
                            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                                view: view_target,
                                depth_slice: None,
                                resolve_target: None,
                                ops: wgpu::Operations {
                                    // Fallback clear color before the central panel renders.
                                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                                    store: wgpu::StoreOp::Store,
                                },
                            })],
                            depth_stencil_attachment: None,
                            timestamp_writes: None,
                            occlusion_query_set: None,
                            multiview_mask: None,
                        });
                        renderer.render(&mut pass.forget_lifetime(), &primitives, &screen);
                    }
                    for id in &textures_delta.free {
                        renderer.free_texture(id);
                    }
                    // Apply all texture deltas to avoid epaint panic on drop.
                    textures_delta.clear();
                    cost.record = recording.elapsed();
                    // Submit any custom egui paint command buffers prior to the composite pass.
                    submitting = Some(Instant::now());
                    if !user.is_empty() {
                        gpu.queue.submit(user);
                    }
                },
            );
            let recorder_drawn =
                recorder_sink_idx.is_some() && !recorder_skipped && composed.is_ok();
            (composed, capture_jobs, recorder_drawn)
        };
        if recorder_drawn {
            self.recorder_drawn = true;
        }
        // Drain swap outcomes when running a surface-less frame (e.g. occluded window capture)
        // so builds that landed at `compose`'s `begin_frame` are reported immediately (ADR-0396).
        if frame.is_none()
            && staging(
                &mut gfx.engine.deck,
                &mut self.keeping,
                &gfx.engine.aimed,
                &mut self.readout.view.staging,
                &mut self.readout.health,
            )
        {
            self.readout.view.costs = costs(&gfx.engine.deck.govern());
            let targets = self.readout.view.pane_decks();
            inspector(
                &gfx.engine.deck,
                &gfx.material,
                &gfx.engine.aimed,
                targets,
                &mut self.readout.view.inspector,
            );
        }
        // Process background frame capture jobs off the render thread (P-0094, ADR-0396).
        let steps_taken = gfx.engine.deck.signals().oscillator().steps_taken();
        karakuri_environment::render::dispatch_capture_jobs(
            capture_jobs,
            gfx.gpu.device.clone(),
            steps_taken,
        );
        // Track engine and panel paint duration across the encoder handover boundary.
        let panel_started = panel_started.expect("`finally` runs on every frame");
        cost.engine = panel_started - engine_started;
        cost.paint = panel_started.elapsed();
        cost.submit = submitting.expect("`finally` runs on every frame").elapsed();
        // Log presentation errors without dropping frames accepted by other sinks.
        if let Err(e) = composed {
            println!("a sink failed to present: {e}");
        }

        // Poll GPU queue timing between submit and present to measure shader duration without idling (P-0095).
        let window_presented = frame.is_some();
        if let Some(frame) = frame {
            let audit = self.costs.audit();
            #[cfg(not(target_arch = "wasm32"))]
            {
                cost.drained = audit
                    .then(|| {
                        let owed = Instant::now();
                        gfx.gpu
                            .device
                            .poll(wgpu::PollType::wait_indefinitely())
                            .is_ok()
                            .then(|| owed.elapsed())
                    })
                    .flatten();
            }
            #[cfg(target_arch = "wasm32")]
            {
                let _ = audit;
                cost.drained = None;
            }

            gfx.gpu.queue.present(frame);

            // The WebXR stereo world, after the window's frame so its submits
            // never interleave with the composed picture's.
            #[cfg(target_arch = "wasm32")]
            if let Some(mut eyes) = self.stereo_matrices {
                let vr_cfg = karakuri_engine::VrConfig {
                    mode: self.readout.view.vr_projection.mode.as_f32(),
                    rings: self.readout.view.vr_projection.rings,
                    facets: self.readout.view.vr_projection.facets,
                    mirror: self.readout.view.vr_projection.mirror,
                    zoom: self.readout.view.vr_projection.zoom,
                };
                eyes.0.vr_config = vr_cfg;
                eyes.1.vr_config = vr_cfg;
                self.stereo_drawn |= super::stereo::draw_world(gfx, &eyes);
            }
        }

        // Record closing tick with real-time measured step count for the session stream (ADR-0297, P-0092, P-0095).
        if let Some(recorder) = self.recording.recorder() {
            recorder.push(Record::Tick { steps });
        }

        self.costs.push(cost);
        App::wants(gfx, &mut self.egui_due, &mut self.costs, asked);
        // Request continuous redraw if any active surface or preview is generating texels (ADR-0164).
        self.costs.live = live;
        // Timestamp clock mode determined by engine calibration probe (P-0095).
        self.costs.clock = gfx.engine.deck.clock();
        // Query panel repaint requests to maintain smooth UI animations.
        self.costs.declared = self.readout.view.animating(self.readout.panel.layout());
        let building = gfx.engine.chain_swap.building().is_some();
        if (window_presented || gfx.projector.is_some())
            && (live || building || gfx.recorder_sink.is_some())
        {
            gfx.window.request_redraw();
            if let Some(projector) = &gfx.projector {
                if let Some(ref window) = projector.window {
                    window.request_redraw();
                }
            }
        }
    }
}
