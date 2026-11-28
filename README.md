<h1 align="center">Luma Dream Machine 2026 - AI Video Generation Studio on Windows 10/11</h1>

<p align="center"><i>Luma Dream Machine 2026 renders short AI video clips from text prompts and reference images on Windows 10/11. This page documents the render pipeline modes, configuration paths, CLI helper, shortcuts, and known failure modes for operators running it in production or on a workstation.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2ea44f?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-23a5d5?style=flat" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Luma Dream Machine 2026 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://semyonmittal.github.io/luma-dream-machine-2026/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#engine-comparison">Engine Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Luma Dream Machine 2026 is a Windows desktop application that turns text prompts and still reference images into short video clips. It bundles three render backends, a local prompt library, and an export pipeline for ad cuts, concept boards, and vertical social formats.

### What It Does

The app accepts a text prompt plus optional reference frames, runs them through a selected diffusion engine, and outputs 3 to 12 second clips at up to 1080p. Preview renders run at draft quality, full renders commit to the GPU queue.

### Who It Is For

Motion designers, ad teams, and concept artists who need fast draft clips on a local workstation before committing to a paid cloud render. Also used by technical admins deploying a shared render box for a small studio.

### What Ships in the Build

The installer delivers the main GUI, the `ldm-cli.exe` helper binary, three engine packs (Fast, Balanced, Cinematic), a sample prompt set, and an FFmpeg export sidecar. Engine packs can be swapped without reinstalling.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 21H2 (x64) | Windows 11 23H2 (x64) |
| CPU | 6-core, AVX2 | 12-core or higher |
| RAM | 16 GB | 32 GB |
| GPU / display | 8 GB VRAM, DirectX 12, 1920x1080 | 16 GB VRAM (RTX 4070 Ti class), 2560x1440 |
| Storage | 25 GB free, SSD | 120 GB free NVMe for render cache |
| Engine VRAM headroom | 2 GB over model load | 4 GB over model load for 1080p clips |

## Key Features

* **Multi-Engine Rendering** , switch between Fast, Balanced, and Cinematic engines per project without restarting the app.
* **Reference Image Conditioning** , supply up to four stills to steer framing and palette across a clip.
* **Draft Preview Queue** , render at half resolution and 12 fps to validate motion before a full commit.
* **Clip Length Control** , set output duration from 3 to 12 seconds with per-second frame interpolation.
* **Batch Prompt Runs** , queue a CSV of prompts and export every result to a single output folder.
* **Hardware Export Profiles** , encode to H.264, HEVC, or ProRes 422 via the bundled FFmpeg sidecar.
* **Prompt Library** , store, tag, and recall prompts with their seed and engine metadata.
* **Headless CLI Helper** , drive renders from `ldm-cli.exe` for scheduled or scripted jobs.

## Configuration

| Path | Purpose |
|------|---------|
| `%LOCALAPPDATA%\Luma\DreamMachine2026\config.toml` | Main application settings and engine selection |
| `%LOCALAPPDATA%\Luma\DreamMachine2026\cache\` | Draft previews and intermediate frame buffers |
| `%APPDATA%\Luma\DreamMachine2026\prompts.db` | Prompt library, tags, and saved seeds |
| `%APPDATA%\Luma\DreamMachine2026\keybinds.json` | User keyboard shortcut overrides |
| `%PROGRAMDATA%\Luma\DreamMachine2026\engines\` | Shared engine packs for all Windows accounts |
| `%PROGRAMDATA%\Luma\DreamMachine2026\logs\` | Rolling diagnostic logs and GPU telemetry dumps |

| Setting | Default | Notes |
|---------|---------|-------|
| `engine.default` | `balanced` | Fast, balanced, or cinematic |
| `render.preview_fps` | `12` | Preview queue frame rate |
| `render.max_clip_seconds` | `8` | Hard cap set by license tier |
| `export.codec` | `h264` | Also accepts `hevc`, `prores422` |
| `update.channel` | `stable` | `stable` or `beta` |
| `telemetry.enabled` | `false` | Anonymous GPU and crash stats only |
| `log.level` | `info` | `trace` for support captures |

## Engine Comparison

| Engine | Avg render time (8s, 720p) | VRAM load | Frame interpolation | When to pick |
|--------|----------------------------|-----------|---------------------|--------------|
| Fast | 38 s | 6.1 GB | Off | Prompt iteration and thumbnail passes |
| Balanced | 74 s | 9.4 GB | 2x | Default for ad cuts and social posts |
| Cinematic | 148 s | 13.8 GB | 4x | Concept art and client-facing hero clips |
| Draft preview | 11 s | 4.2 GB | Off | Validating motion before a full commit |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| New render job | `Ctrl+N` |
| Open prompt library | `Ctrl+P` |
| Add reference image | `Ctrl+I` |
| Queue draft preview | `F5` |
| Commit full render | `F9` |
| Cancel active render | `Esc` |
| Toggle preview overlay | `Tab` |
| Export last clip | `Ctrl+E` |
| Open settings | `Ctrl+,` |
| Toggle tray window | `Ctrl+Shift+L` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--prompt` | string | Text prompt for the job |
| `--image` | file path | Reference image, repeatable up to 4 times |
| `--engine` | `fast` / `balanced` / `cinematic` | Select render engine |
| `--seconds` | 3 to 12 | Clip duration |
| `--out` | folder | Output directory for the encoded clip |
| `--codec` | `h264` / `hevc` / `prores422` | Export codec |
| `--batch` | csv file | Run a CSV of prompts |
| `--log-level` | `trace` / `info` / `warn` | Override log verbosity |

```bash
ldm-cli.exe --prompt "neon alley at dusk, slow pan" --image ref01.png --engine balanced --seconds 8 --out D:\renders\alley --codec h264
```

| Exit Code | Meaning |
|-----------|---------|
| `0` | Render completed and wrote to output folder |
| `2` | Invalid flag or missing prompt |
| `3` | GPU out of VRAM during commit |
| `4` | Engine pack missing or corrupt |
| `5` | Output folder not writable |

## Troubleshooting

### Render stalls at 97 percent

The commit phase hangs when the GPU driver times out during final frame interpolation.

1. Open Settings and switch the engine to Balanced.
2. Close other GPU consumers (browsers with hardware acceleration, OBS).
3. Set `render.max_clip_seconds` to 6 for the failing job and retry.
4. Update the GPU driver to the vendor's current Studio branch.
5. If it persists, run `ldm-cli.exe --log-level trace` and attach the dump from `%PROGRAMDATA%\Luma\DreamMachine2026\logs\`.

### Reference image ignored in output

The clip renders but does not reflect the supplied image's framing.

1. Confirm the image is under 4096 px on the long edge and in PNG or JPG.
2. Check `keybinds.json` has not remapped `Ctrl+I`.
3. Raise the reference strength in the prompt panel before committing.
4. Re-add the image and verify it appears in the reference thumbnail row.

### CLI jobs fail with exit code 4

The helper cannot load the requested engine pack.

1. Verify `%PROGRAMDATA%\Luma\DreamMachine2026\engines\` contains the pack folder.
2. Re-run the installer's "Repair engine packs" option.
3. Ensure the account has read access to the ProgramData engine directory.
4. Retry with `--engine fast` to isolate a single corrupt pack.

### Export produces a zero-byte file

The FFmpeg sidecar cannot write to the target folder.

1. Confirm the `--out` folder exists and the account can write to it.
2. Check antivirus quarantine logs for `ffmpeg.exe`.
3. Re-run the export from the GUI with `Ctrl+E` to a local drive.
4. Switch the codec to `h264` and retry.

## FAQ

### Can I move render jobs to a second machine mid-queue?

Yes, if both machines share the `%APPDATA%` prompts database and the engine packs. Pause the queue, copy the job JSON to the target's `cache\jobs\` folder, and resume there.

### Does the CLI respect the GUI's engine settings?

No. `ldm-cli.exe` reads `--engine` and defaults to `balanced` when the flag is absent, ignoring `engine.default` in `config.toml`. Pass the flag explicitly in scripts.

### How do I preserve a seed across prompt edits?

Open the prompt in the library, lock the seed with the pin icon in the seed field, then edit the text. The pinned seed is stored alongside the prompt entry and reused on the next render.

## Notes

Luma Dream Machine is a product of Luma AI. Windows, DirectX, and ProRes are referenced for compatibility only. Engine timings reflect a reference workstation and will vary with GPU model and driver version.