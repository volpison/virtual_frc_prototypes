# Decision log

One short paragraph per decision, newest last: what was decided, why, and what was left out. Future you forgets the why.

Template for a new entry:

```
## Short title (YYYY-MM)

Decided: …
Why: …
Left out: … (and when to revisit it, if ever)
```

The first entries below came from Fabulator and apply to every project started from this template. Change them if a project decides otherwise, and say so in a new entry.

## Docs live in the repository (2026-11)

Decided: documentation is Markdown under `docs/`, next to the code, with a short README that links to it.
Why: it changes in the same pull request as the code, it is reviewed with it, and a link check can keep it healthy. A wiki drifts away from the code.
Left out: a hosted documentation site. Add one only when readers need it.

## Every change is a pull request from a branch (2026-11)

Decided: nothing is pushed to `main`; each change is a pull request with one topic and a "Check before merging" list.
Why: small, checked changes are easy to review and easy to undo, and CI judges them before they land.
Left out: direct pushes, even for tiny fixes.

## A new kind of document keeps its data under one key (2026-11)

Decided: when a project learns a new kind of document, all of its data lives under one key named after it (`"game": { ... }`).
Why: kinds do not mix their lists with the shared parts, and an older version that does not know the kind leaves the key untouched.
Left out: moving every kind into a common `world` and `document` layout; it would touch everything without adding a feature, and a minimum reader version makes it safe to do later as its own step.

## Releases are one command and a tag check (2026-11)

Decided: the version is changed everywhere by one command (`node scripts/version.mjs set`), and the release workflow refuses a tag that does not match. It creates a draft release; a person publishes it.
Why: Fabulator keeps its version in five files; they drifted before this existed, and an installer was once named from the wrong one. A draft keeps the last decision with a person.
Left out: publishing automatically, and any particular build: each project adds its own build steps to the workflow.

## Pure moves and behaviour changes are separate pull requests (2026-11)

Decided: a refactor that changes no behaviour is its own pull request.
Why: a pure move is easy to check (the tests do not change); a mixed one hides mistakes.
Left out: "while I am here" fixes in a move.

## Recipes are copy-in, not built in (2026-11)

Decided: stack-specific material (Tauri + Svelte, Python desktop) lives in `docs/recipes/` and inactive workflow files in `recipes/`; the template's active CI only checks docs.
Why: the template stays language-neutral and green on its own, and a project copies only what its stack needs. The older projects' code was not carried over, only their habits.
Left out: a full starter app per stack. Add one only when two projects have needed the same scaffolding.

## Rust with wgpu and winit for the prototype (2026-11)

Decided: the prototype stays in Rust, drawing with wgpu in a winit window, as it was received.
Why: it is already built that way, one code base reaches Windows, Linux and macOS, and a Rust core can later be reused in a library or a native layer.
Left out: a separate rewrite in C++ or C#. Revisit if a system-level driver needs it; a driver is its own project.

## Format first, then move, then change (2026-11)

Decided: the first pull requests are rustfmt formatting only, then project setup, then the split of `src/main.rs` into modules, and only after those any behaviour change.
Why: [the conventions](../../CONVENTIONS.md#4-workflow-small-checked-boring) keep pure moves apart from behaviour changes, and nothing here could be compiled in the author's environment, so each step has to stay small enough to review by eye.
Left out: fixing the [known issues](known-issues.md) in the same pull requests.

## Flip neighbouring codes with spatiotemporal noise (2026-11)

Decided: the direction is dithering between neighbouring 8-bit codes, with a different phase per pixel, instead of flipping two chosen colors across the whole window.
Why: that is what real FRC does, and it is where flicker stays below what the eye notices. The present demo is a proof of the principle only.
Left out: keeping the two-color flip as the main feature. It may stay as a test view.

## The program owns the rounding to 8 bits (2026-11)

Decided: render to a non-sRGB surface and do the color encoding and the dithering in the shader.
Why: FRC needs to know exactly which two integer codes reach the monitor; an sRGB surface rounds where we cannot see or control it, and the software path currently rounds in linear space.
Left out: relying on the driver's own dithering.

## Pace by the monitor, not by a timer (2026-11)

Decided: vsync (`Fifo`) is the default, the pattern advances once per frame actually shown, and the loop is driven by redraw requests, not polling. `Immediate` and `Mailbox` stay as experiments.
Why: a pattern that skips or repeats a refresh gives the wrong average. A busy loop also wastes the power this project wants to save.
Left out: a software timer built from the reported refresh rate.

## A system-wide layer is a later, separate project (2026-11)

Decided: this repository stays a prototype and a reusable core. A virtual display driver, a compositor hook or a desktop capture layer is investigated only after the core works on a real monitor.
Why: a program can only control its own window. A system-wide layer adds a frame of latency, and games in exclusive fullscreen and protected video may bypass it.
Left out: starting the driver now.

## Licence is MIT only (2026-11)

Decided: the project is under the MIT licence alone. `Cargo.toml` said "MIT OR Apache-2.0" when the project was received; the owner does not want the Apache licence, so it was dropped.
Why: MIT is short and permissive, and nothing here needs the explicit patent grant that Apache adds.
Left out: dual licensing. Revisit if the core becomes a library that companies want a patent grant from.

## CI runs on Windows and Linux (2026-11)

Decided: the Rust jobs run on `windows-latest` and `ubuntu-latest`; macOS is not covered yet.
Why: Windows is where high-refresh gaming monitors are mostly used; Linux is cheap and catches portability mistakes.
Left out: macOS, until someone uses it there.

## Split by responsibility before any fix (2026-11)

Decided: `src/main.rs` was cut into `app`, `state`, `software` and `render` (with `shaders` and `present` inside it) in one pull request that moves code and changes nothing else. Only `mod` and `use` lines and `pub(crate)` visibility were added; the moved code was checked line by line against the original.
Why: the known issues all need changes inside these areas, and a fix is easy to review only once the area has its own file. Nothing could be compiled in the author's environment, so CI is the check that the move is complete.
Left out: moving the pattern maths out of `state.rs` into a core (the next step), and renaming anything.

## The pure rules live in `src/frc/`, tested in the same files (2026-11)

Decided: the flip pattern and the color maths were taken out of `state.rs` into `src/frc/` (`pattern.rs`, `color.rs`), which uses no other crate. Their tests sit beside them under `#[cfg(test)]`. `state.rs` now calls them.
Why: these are the rules the later steps will change most, and they can now be tested without a window, a GPU or a download. The extraction changes no behaviour: the old inline code and the new functions were compared on 12.7 million cases and agree on all. The module is not called `core`, because that clashes with Rust's own `core` crate.
Left out: a `tests/` folder (a binary crate has no library to import; revisit when `frc` becomes a library crate), and moving `pack_bgra` into `frc` (it belongs with the rounding to 8 bits, roadmap step 4).

## The program rounds to 8 bits, once, and picks the surface to match (2026-11)

Decided: `frc::color::to_code` (encode to sRGB, round to the nearest code) is the only place that rounds a color to 8 bits. The renderer prefers a surface that stores plain codes and hands it `code / 255`; if only an sRGB surface exists, it hands the light level of that code, so the same code comes out. The software path packs the same codes, and its texture is sRGB when the surface is, so the codes survive unchanged.
Why: FRC needs to know exactly which two neighbouring codes reach the monitor. Before, the GPU path left the rounding to the card and the software path rounded light before encoding it, so the two paths disagreed and dark colors banded.
Left out: a dither shader (roadmap step 6), and a 10-bit surface. The codes the GPU path shows can differ from before only by the card's own rounding at an exact halfway point.

## Colors stay linear-light values until step 4b (2026-11)

Decided: step 4a does not change what a color in the program means (linear light, 0.0 to 1.0, edited in steps of 0.02). Editing in 8-bit codes with neighbouring defaults is step 4b, its own pull request.
Why: 4a then changes the pipeline without changing what the demo looks like, apart from the banding fix, and 4b is the visible redesign that needs a real monitor and a person to judge.
Left out: converting the state to codes in the same pull request.

## Colors are 8-bit codes, and the plain side is the nearest code (2026-11)

Decided: the two colors are stored and edited as 8-bit codes (0 to 255 per channel), start one code apart (127 and 128), and move by 1 per key press, or 10 with Shift. The plain half of the side-by-side view shows `frc::color::mix` of the two codes: the mix is made in light, weighted by how often A is shown, and rounded to the nearest code.
Why: frame rate control is about neighbouring codes, so the demo should speak in codes. The eye adds light, so the mix is made in light, not in codes (half black and half white light is code 188, not 127). Weighting by the pattern fixes a mismatch: with 2:1 or 3:1 the flipping side averages to 2/3 or 3/4 of A, but the plain side always showed the 1:1 average.
Left out: showing the exact in-between color on the plain side (an 8-bit screen cannot; a 10-bit surface could, later), a Shift-free way to cross the whole range (key repeat is still ignored), and a gradient test pattern, which would show the effect better than two flat halves.

## Frames are driven by the display, not by a timer (2026-11)

Decided: the frame loop is a chain of redraw requests. Each `RedrawRequested` draws one frame, and when it was shown the pattern moves one step, the frame is timed, and the next redraw is requested. The control flow is `Wait`. There is no software timer, no polling and no per-frame check of elapsed time. With vsync (`Fifo`) showing a frame waits for the monitor, so the program is paced by the display itself.
Why: the pattern only works if it moves exactly one step per refresh. A timer made from the reported refresh rate (143.98, not 144) drifts against the real one and gives beats; polling kept a core at 100%. Advancing only on a frame that was shown keeps the pattern in step when a frame is lost.
Left out: a frame cap for vsync off. That mode now draws as fast as it can, which is what it really does; it stays as an experiment. When the surface cannot give a frame (a hidden window) the loop sleeps 8 ms instead of spinning.

## Frame timing is measured in pure code and reported only when something is wrong (2026-11)

Decided: `frc::timing` takes the time of each shown frame from the caller and reports once a second: frames, frame rate, mean, p99 and max time between frames, and missed refreshes. A refresh counts as missed from 1.5 periods between frames on; a gap over half a second is a pause, not a loss. The terminal gets a warning only when vsync is on and the report shows a problem (lost refreshes, a slow tail, or an average more than 5% off the refresh rate); otherwise it is a debug line (`RUST_LOG=debug`). The title bar shows the frame and missed counts.
Why: the missed refresh is the failure that breaks the effect, so it must be visible and countable, and a mean frame rate hides it. Keeping the clock outside makes the rules testable.
Left out: a log file and an export of timing data (listed under later), and measuring when the monitor really shows a frame (needs platform presentation statistics, which wgpu does not give).

## The frame counter starts over at 720,720 (2026-11)

Decided: the counter that selects the pattern's frame starts over at 720,720, a multiple of every cycle length from 2 to 16.
Why: wrapping at 2^32 made a cycle that does not divide it (3 or 5 frames) jump once after about 190 days.
Left out: longer cycles than 16 frames; revisit with the dither step.

## The gradient test pattern is an ordered dither drawn by the processor (2026-11)

Decided: the gradient view ramps each channel from color A to color B across the window. The top half rounds to the nearest code (bands); the bottom half rounds up or down by a 4 by 4 Bayer threshold that shifts by four steps each frame, so the pattern repeats every 4 frames (4 divides 720,720). It lives in `src/frc/gradient.rs` and is drawn by the CPU path in both drawing methods.
Why: a gradient shows the effect to the eye far better than two nearly equal flat colors. An ordered dither is simple and exactly testable (a block averages to the value on every frame). A CPU version needs no new shader, and a shader error only shows at run time, which cannot be checked here.
Left out: a GPU version (revisit with step 7), blue noise (step 7), and making the plain half and the dithered half share light-space averaging (the ramp is in codes, not light).

## The gradient has a time-only dither, and the title names what draws (2026-11)

Decided: key T switches the gradient's bottom half between the ordered dither and a time-only one (one number for the whole screen per frame: 2, 6, 10, 14 over four frames). The title bar shows the dither style, and says "Software" whenever the processor draws, which includes the gradient with the GPU method selected. `AppState::draws_on_cpu` is the single place that decides it.
Why: the ordered pattern mixes space and time, so it cannot tell whether the monitor's temporal behaviour works on its own. The title said "GPU" for a frame the processor drew.
Left out: the title still shows the chosen method nowhere when the gradient overrides it; revisit if that confuses.

## Blue noise is built at start-up and shifted by frame (2026-12)

Decided: the blue-noise tile (32 by 32, wrapping) is made once by void-and-cluster from a fixed seed, in `src/frc/noise.rs`, with no new crate. The gradient's third style shifts each pixel's rank by one of 16 evenly spaced steps per frame, taken in bit-reversed order, so a pixel visits 16 evenly spaced thresholds in 16 frames (16 divides 720,720) and neighbouring frames differ by about half the range. It is built when the program starts so no frame pays for it.
Why: ordered dithering shows a regular net. Blue noise looks like grain, which the eye ignores better. The shift per frame keeps each frame's share of rounded-up pixels exact and makes each pixel's average within 1/16 of a code.
Left out: replacing the duty and checkerboard demos (7b), a GPU version, and a 3-D tile made for time as well as space (the shifted 2-D tile is simpler; revisit if the flicker looks bad). The closest pair of low ranks is 2 pixels, not the ideal 3: good enough, and the window-spread test is the one that matters.

## ΔE2000 is a later idea, not scheduled (2026-12)

Decided: no ΔE2000 for now. If it comes, it starts as a pure scoring function checked against published test pairs, plus an experiment on how far today's light-space mix is from the target; a chooser of code pairs only if that shows a gap.
Why: the eye integrates light, so the light-space mix already predicts the average; ΔE2000 scores it, it does not change it. Its lower weight near black and white is modest, and its cost is too high for every pixel.
Left out: any use in the frame loop. Listed under Later in the roadmap.
