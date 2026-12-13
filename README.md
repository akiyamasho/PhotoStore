# PhotoStore

PhotoStore is a Rust-native image editor maintained as a personal fork of PhotoCraft. It is an independent project; no upstream sync relationship is configured.

![Rust 1.95+](https://img.shields.io/badge/Rust-1.95%2B-b7410e?style=flat-square&logo=rust)
![Platforms](https://img.shields.io/badge/platforms-macOS%20%7C%20Windows%20%7C%20Linux-2f7bf5?style=flat-square)
![License](https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-3a3a3a?style=flat-square)

## Install

[Download PhotoStore 0.21.12 for Apple Silicon](https://github.com/akiyamasho/PhotoStore/releases/tag/v0.21.12) · [Release notes](docs/releases/0.21.12.md)

Use **Help → Check for Updates…** to check stable releases with your existing GitHub CLI authentication. The macOS app and CLI use the persistent local PhotoStore signing certificate. See [in-app updates](docs/app-updates.md).

To install from source, use Rust stable 1.95+.

```sh
CARGO_BUILD_JOBS=1 cargo install --path apps/photostore --bin photostore --locked
CARGO_BUILD_JOBS=1 cargo install --path apps/photostore-cli --bin photostore-cli --locked
```

## Build and run

```sh
CARGO_BUILD_JOBS=1 cargo build --release -p photostore -p photostore-cli
./target/release/photostore
./target/release/photostore-cli --help
```

## Video Timeline

Turn on **Snapping** in the timeline toolbar. Drag a video or still clip horizontally in its row, or drag either trim handle. A turquoise line shows when an edge aligns with a clip start or end above or below. Turn snapping off for free positioning. Zoom in to make finer adjustments.

| Action | macOS controls |
| --- | --- |
| Zoom in or out | Use the slider, ⌘+ or ⌘− over the timeline |
| Zoom around the pointer | Hold ⌘ and turn the MX Master thumb wheel over the tracks |
| Scroll horizontally | Hold ⇧ and turn the wheel |
| Show the whole timeline | Click **Fit** or press ⇧Z |
| Create a Video Group | Drag onto another row. Drop on the left half to insert before or the right half to insert after |
| Extend the timeline | Move a clip beyond the end or increase **Duration (frames)** |
| Remove unused time | Click **Fit timeline to content** |

See the [timeline controls release notes](docs/releases/0.21.10.md) and [cropped export and layer clip notes](docs/releases/0.21.9.md) for details and verification limits.

## Notebook View

**Notebook View** treats each top-level PSD layer or group as a page, in the same top-to-bottom order as the Layers panel. A group and its children appear together. Choose **Pages…** to find a page by name or number, or move it up or down. Reordering changes the actual layer stack and supports Undo. Choose **Layers** to see the full composite again.

![Notebook View showing the Cup study group as page two of four](docs/screenshots/0.21.1/notebook-view.webp)

| Notebook shortcut on macOS | Action |
| --- | --- |
| ⌘K | Open Pages and focus page search |
| ⌘⇧X | Previous page |
| ⌘⇧C | Next page |

![Pages dialog showing four pages with thumbnails, search and reorder controls](docs/screenshots/0.21.1/notebook-pages.webp)

[Notebook View release notes](docs/releases/0.21.1.md)

## Earlier releases

**File → Save** and **⌘S** also update eligible single-layer JPEG and PNG files in place. [Image save details](docs/releases/0.20.9.md).

The [0.20.8 timeline release](docs/releases/0.20.8.md) describes the retained preview and clip
editing workflows and their verification limits.

The [0.20.4 layer/audio fixes](docs/releases/0.20.4.md) and prior layer/input workflows remain.
Native display scanout, audio-device and pan/Cintiq acceptance remain manual. Measurements must
identify resolution, source count, hardware, scope and cold/warm behavior; no blanket CapCut parity
or unlimited-source claim follows from a benchmark.

The [0.20.2 performance/cadence release](docs/releases/0.20.2.md) retains persistent decoding,
shared COW frames/banks, complete fixture cadence and adaptive derived media. Fixed 64 MiB timeline
authoring thresholds use configured Memory Usage with background cancellation and atomic undo.
Core preparation benchmarks are separate from native displayed FPS. Native v3 archives retain
editable layers, Smart Objects and timeline data; older readers may ignore newer optional playback
intent. HDR conversion and full Photoshop/CapCut parity remain unsupported/unverified; distinct
codec, recording-archive, Smart-transform and configurable load quotas remain documented.

The previous [0.20.0 release](https://github.com/akiyamasho/PhotoStore/releases/tag/v0.20.0) added
source identity/relinking, rational project rates, optional proxies, sample-clocked native audio,
affine Smart animation and original-source exports.
The prior [0.19.0 release](https://github.com/akiyamasho/PhotoStore/releases/tag/v0.19.0) includes
rename text clipboard support, 1 px brush decrease, drawing, cursor and PSD timelapse fixes.

The previous [0.18.3 release](https://github.com/akiyamasho/PhotoStore/releases/tag/v0.18.3) added the
selection-scoped Generative Fill context bar, retained in this release.

## Generative Fill

Select an area, choose **Edit → Generative Fill…**, enter a prompt, and choose **Generate**.
The full image provides context. Results arrive on an undoable layer, clipped to the selection
and matched to surrounding colors and lighting.

![Simple Generative Fill prompt](docs/screenshots/0.17.1/generative-fill-dialog.png)

Configure Local Codex or a custom provider in **Preferences → Generative Fill**. If local setup
is incomplete, **Open Settings** takes you directly there and keeps your prompt.

![Generative Fill settings](docs/screenshots/0.17.1/generative-fill-settings.png)

![Context-matched Codex sailboat](docs/screenshots/0.17.1/generative-fill-result.png)

See [setup and adapter contract](docs/generative-fill.md) and [capture evidence](docs/screenshots/0.17.1/evidence.md).
Initial scope: sRGB RGB documents up to 25 million pixels, with 8-bit PNG provider interchange.

## Historical preview screenshots

These 0.16.1 preview captures show a Lasso-selected pixel layer resized freely and then resized inward with Shift constraining its current aspect ratio. They remain historical preview evidence, not 0.16.2 release evidence. See the [0.16.1 release notes](docs/releases/0.16.1.md) and [capture evidence](docs/screenshots/0.16.1/evidence.md).

![Lasso selection resized freely](docs/screenshots/0.16.1/lasso-free-resize.png)

![Lasso selection resized inward with Shift constraining its aspect ratio](docs/screenshots/0.16.1/lasso-shift-resize.png)

Earlier 0.16.0 development-preview captures show raster and video Position/Opacity tracks. See the [capture evidence](docs/screenshots/0.16.0/evidence.md) and [v0.16.0 release](https://github.com/akiyamasho/PhotoStore/releases/tag/v0.16.0).

![Raster Position and Opacity tracks](docs/screenshots/0.16.0/raster-position-opacity.webp)

![Video Position and Opacity tracks](docs/screenshots/0.16.0/video-position-opacity.webp)

Historical captures remain linked with their original provenance: [0.14.0 close and timeline evidence](docs/screenshots/0.14.0/evidence.md) and [0.13.1 toolbar/shortcut evidence](docs/screenshots/0.13.1/evidence.md).
