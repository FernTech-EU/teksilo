<!-- SPDX-License-Identifier: MPL-2.0 -->
<!-- SPDX-FileCopyrightText: 2027 FernTech -->

# Probes for gpu-kit.md

Run from the repository root. None opens a window. Results are in
[../gpu-kit.md](../gpu-kit.md), section 5.

| Probe | What it answers | Command |
| --- | --- | --- |
| `shared_lines.py` | How many identical lines the four `GpuView` examples share | `python3 engineering/brainstorms/gpu-kit-probes/shared_lines.py` |
| `kit/tests/through_gpu_view.rs` | Do units drawn in the application's own pass fit `teksilo-gpu` unchanged, and take glam types without naming glam | `cargo test --release --manifest-path engineering/brainstorms/gpu-kit-probes/kit/Cargo.toml --target-dir engineering/brainstorms/gpu-kit-probes/kit/target --test through_gpu_view -- --nocapture` |
| `kit/src/bin/capacity.rs` | How many wide lines and triangles this GPU draws at 1920x1080, depth, 4 samples | same, with `cargo run --release ... --bin capacity` |
| `kit/src/bin/scene_items.rs` | What N visible lightweight items cost a `SceneView` per pan step | same, with `--bin scene_items` |
| `scene-batching.patch` | What a visible item costs when the renderer does not empty its batch at each transform and rectangle | Since applied to `teksilo-render`. To compare, check out `0d864e5f1`, where it applies, and run `scene_items` with and without it |
| `kit/src/bin/same_picture.rs` | That the patch changes no pixel: same hashes before and after | same, with `--bin same_picture` |
| `glam-weight/` | What glam costs a build alone | `cd engineering/brainstorms/gpu-kit-probes/glam-weight && time RUSTC_WRAPPER= cargo build --target-dir target` |

`kit/` is a probe, not the start of the library: it has two units, one camera
matrix and no input, and its names are not proposals.

The `kit` probe's target directory takes about 1.6 GiB; it was deleted after
the runs recorded in the document.
