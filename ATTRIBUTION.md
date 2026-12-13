# Attribution

Every non-code asset in this repository, with its author, source and license. The original
PhotoCraft code and assets retained in this fork are MIT OR Apache-2.0 (see [`LICENSE-MIT`](LICENSE-MIT),
[`LICENSE-APACHE`](LICENSE-APACHE) and [`NOTICE`](NOTICE)). When you add an asset, add a row here
in the same change; third-party assets must be permissively licensed and keep their license file
next to them.

## Bundled in the app

| Path | Title | Author | Source | License |
|---|---|---|---|---|
| `third_party/egui-winit` | egui-winit 0.36.2, with macOS activation click-through disabled | Emil Ernerfeldt and contributors | [Upstream source](https://github.com/emilk/egui/tree/49682f8baa058bf49e011035cfbd6e825f88a5ef/crates/egui-winit) | [MIT](third_party/egui-winit/LICENSE-MIT) or [Apache-2.0](third_party/egui-winit/LICENSE-APACHE) |
| `crates/ui-egui/src/i18n/el.tsv` | Greek UI translations | PhotoCraft contributors | Original translations of PhotoCraft's English labels | MIT OR Apache-2.0, [`LICENSE-translations.txt`](crates/ui-egui/src/i18n/LICENSE-translations.txt) |
| `crates/ui-egui/src/i18n/de.tsv` | German UI translations | PhotoCraft contributors | Original translations of PhotoCraft's English labels | MIT OR Apache-2.0, [`LICENSE-translations.txt`](crates/ui-egui/src/i18n/LICENSE-translations.txt) |
| `crates/ui-egui/src/i18n/it.tsv` | Italian UI translations | PhotoCraft contributors | Original translations of PhotoCraft's English labels | MIT OR Apache-2.0, [`LICENSE-translations.txt`](crates/ui-egui/src/i18n/LICENSE-translations.txt) |
| `crates/ui-egui/src/i18n/ko.tsv` | Korean UI translations | PhotoCraft contributors | Original translations of PhotoCraft's English labels | MIT OR Apache-2.0, [`LICENSE-translations.txt`](crates/ui-egui/src/i18n/LICENSE-translations.txt) |
| `crates/ui-egui/src/i18n/nl.tsv` | Dutch UI translations | PhotoCraft contributors | Original translations of PhotoCraft's English labels | MIT OR Apache-2.0, [`LICENSE-translations.txt`](crates/ui-egui/src/i18n/LICENSE-translations.txt) |
| `crates/ui-egui/src/i18n/pl.tsv` | Polish UI translations | PhotoCraft contributors | Original translations of PhotoCraft's English labels | MIT OR Apache-2.0, [`LICENSE-translations.txt`](crates/ui-egui/src/i18n/LICENSE-translations.txt) |
| `crates/ui-egui/src/i18n/pt-br.tsv` | Brazilian Portuguese UI translations | PhotoCraft contributors | Original translations of PhotoCraft's English labels | MIT OR Apache-2.0, [`LICENSE-translations.txt`](crates/ui-egui/src/i18n/LICENSE-translations.txt) |
| `crates/ui-egui/src/i18n/uk.tsv` | Ukrainian UI translations | PhotoCraft contributors | Original translations of PhotoCraft's English labels | MIT OR Apache-2.0, [`LICENSE-translations.txt`](crates/ui-egui/src/i18n/LICENSE-translations.txt) |
| `assets/fonts/Inter-Regular.ttf`, `Inter-Medium.ttf`, `Inter-SemiBold.ttf` | Inter 4.001 (UI font) | The Inter Project Authors (Rasmus Andersson) | <https://github.com/rsms/inter> | SIL OFL 1.1, [`assets/fonts/OFL-Inter.txt`](assets/fonts/OFL-Inter.txt) |
| `assets/fonts/JetBrainsMono-Regular.ttf` | JetBrains Mono 2.305 (numeric font) | The JetBrains Mono Project Authors | <https://github.com/JetBrains/JetBrainsMono> | SIL OFL 1.1, [`assets/fonts/OFL-JetBrainsMono.txt`](assets/fonts/OFL-JetBrainsMono.txt) |
| `assets/icons/*.svg` except `slice-knife.svg`, `clip-below.svg`, `clip-release.svg`, `layer-mask.svg`, `adjustment-layer.svg`, `eraser-background.svg`, `eraser-magic.svg`, `lasso-magnetic.svg`, `direct-select.svg`, `bandage-sparkle.svg`, `painting-symmetry.svg`, `tool-*.svg` and `symmetry-*.svg` (110 files) | Lucide icons | Lucide Icons and Contributors | <https://github.com/lucide-icons/lucide> (`icons/<name>.svg`; `align-*` are now named `text-align-*` upstream) | ISC, [`assets/icons/LICENSE-lucide.txt`](assets/icons/LICENSE-lucide.txt) |
| `assets/icons/{check,chevron-down,chevron-right,chevron-up,chevrons-left,chevrons-right,circle,clock,compass,info,link,link-2,lock,minus,monitor,moon,move,navigation,plus,search,square,trash,triangle,type,x,zoom-in}.svg` | Lucide icons derived from Feather (subset of the row above) | Cole Bemis (Feather), Lucide Contributors | <https://github.com/feathericons/feather> via Lucide | MIT (Feather) and ISC (Lucide), [`assets/icons/LICENSE-lucide.txt`](assets/icons/LICENSE-lucide.txt) |
| `assets/icons/slice-knife.svg` | Slice tool glyph | PhotoCraft contributors | Original work | MIT OR Apache-2.0 |
| `assets/icons/clip-below.svg`, `assets/icons/clip-release.svg` | Clipping-mask cursors (⌥ over the line between two layers): a hooked arrow onto the layer below; the same with a small "no" badge to release | PhotoCraft contributors | Original work | MIT OR Apache-2.0 |
| `assets/icons/layer-mask.svg`, `assets/icons/adjustment-layer.svg` | Layers panel footer glyphs: Add a mask (a frame around a solid disc) and New Fill or Adjustment Layer (a circle, one half solid), drawn on Lucide's 24 px grid and stroke | PhotoCraft contributors | Original work | MIT OR Apache-2.0 |
| `assets/icons/eraser-background.svg`, `assets/icons/eraser-magic.svg` | Background Eraser and Magic Eraser tool glyphs: Lucide `eraser` plus added marks | Lucide Icons and Contributors; marks by PhotoCraft contributors | Derived from <https://github.com/lucide-icons/lucide> `icons/eraser.svg` | ISC, [`assets/icons/LICENSE-lucide.txt`](assets/icons/LICENSE-lucide.txt) |
| `assets/icons/bandage-sparkle.svg` | Remove tool glyph: Lucide `bandage` moved down, plus a sparkle mark | Lucide Icons and Contributors; mark by PhotoCraft contributors | Derived from <https://github.com/lucide-icons/lucide> `icons/bandage.svg` | ISC, [`assets/icons/LICENSE-lucide.txt`](assets/icons/LICENSE-lucide.txt) |
| `assets/icons/direct-select.svg` | Direct Selection tool glyph: Lucide `mouse-pointer-2` plus an anchor square | Lucide Icons and Contributors; square by PhotoCraft contributors | Derived from <https://github.com/lucide-icons/lucide> `icons/mouse-pointer-2.svg` | ISC, [`assets/icons/LICENSE-lucide.txt`](assets/icons/LICENSE-lucide.txt) |
| `assets/icons/painting-symmetry.svg` | Painting symmetry glyph: Lucide `heart` with a central axis | Lucide Icons and Contributors; adapted by @shorbank | Derived from <https://github.com/lucide-icons/lucide> `icons/heart.svg` | ISC, [`assets/icons/LICENSE-lucide.txt`](assets/icons/LICENSE-lucide.txt) |
| `assets/icons/symmetry-{vertical,horizontal,dual,diagonal}.svg` | Painting symmetry axis glyphs | @shorbank | Original work; supplied SVG line geometry centred on a common square canvas, stroke adjusted to match the painting-symmetry glyph | MIT OR Apache-2.0, [`assets/icons/LICENSE-symmetry-axes.txt`](assets/icons/LICENSE-symmetry-axes.txt) |
| `assets/icons/lasso-magnetic.svg` | Magnetic Lasso tool glyph, adapted from "Magnetic Lasso Tool" (redrawn on the 24 px toolbar grid) | Lil' Seal (Noun Project); adapted by PhotoCraft contributors | <https://thenounproject.com/icon/magnetic-lasso-tool-177513/> | CC BY 3.0, [`assets/icons/LICENSE-noun-magnetic-lasso.txt`](assets/icons/LICENSE-noun-magnetic-lasso.txt) |
| `assets/icons/tool-lasso-loop.svg`, `assets/icons/tool-paint-bucket.svg`, `assets/icons/tool-pen-nib.svg` | Dedicated Lasso, Paint Bucket, and Pen tool glyphs | PhotoStore contributors | Original artwork | MIT OR Apache-2.0, [`assets/icons/LICENSE-photostore-tools.txt`](assets/icons/LICENSE-photostore-tools.txt) |
| `assets/dict/en_US-scowl-50.txt.gz` | English word list for Check Spelling (SCOWL 2020.12.07, size 50, en_US; 72,403 words) | Kevin Atkinson and the SCOWL contributors | <http://wordlist.aspell.net/> | SCOWL license (permissive, keep the notice), [`assets/dict/LICENSE-SCOWL.txt`](assets/dict/LICENSE-SCOWL.txt), which also has the build recipe |
| `crates/cms/profiles/photostore-coated-cmyk.icc` | PhotoStore Coated CMYK (synthetic) ICC profile | PhotoCraft contributors (generated by `photostore-cms`, `src/synth.rs`) | Original work, see [`crates/cms/README.md`](crates/cms/README.md) | CC0-1.0 |
| `assets/app-icon/photostore.svg`, `photostore-small.svg`, `photostore-1024.png`, `photostore.icns`, `photostore.ico`, and `hicolor/*/apps/ai.photostore.app.{png,svg}` | PhotoStore photographic-print mark | PhotoStore project with GPT Image | [Original design and prompt](docs/design/2026-12-13/photo-print-brand/prompt.md) | MIT OR Apache-2.0, [asset license](assets/app-icon/LICENSE.txt) |
| `crates/ui-egui/src/theme.rs` (Solarized Dark palette) | Solarized colour scheme used by the Solarized Dark theme | Ethan Schoonover | <https://ethanschoonover.com/solarized/> | MIT, [`LICENSE-solarized.txt`](crates/ui-egui/src/LICENSE-solarized.txt) |

### Optional build input: craft-fonts (not files in this repo)

Builds made with `CRAFT_FONTS_DIR` embed fonts from
[storytold/craft-fonts](https://github.com/storytold/craft-fonts) at a pinned commit; no font file
from it is committed here. Per-file authors, sources and licences:
[craft-fonts `ATTRIBUTION.md`](https://github.com/storytold/craft-fonts/blob/main/ATTRIBUTION.md).

| Font (embedded at build time) | Use | License |
|---|---|---|
| BIZ UDPGothic Regular, Bold (Morisawa) | Japanese UI and sans Type fallback (desktop) | SIL OFL 1.1, shipped as `OFL-biz-ud-pgothic.txt` |
| Shippori Mincho Regular (FONTDASU) | Japanese serif Type fallback (desktop) | SIL OFL 1.1, shipped as `OFL-shippori-mincho.txt` |
| BIZ UDMincho Regular (Morisawa) | Japanese serif Type fallback (desktop) | SIL OFL 1.1, shipped as `OFL-biz-ud-mincho.txt` |

The other built-in ICC profiles and the generated LUT looks are produced by code at runtime
(`crates/cms/src/builtin.rs`, `crates/cms/src/lutfile.rs`) and dedicated to the public domain
(CC0-1.0); they are not separate files.

## Documentation and README

| Path | Title | Author | Source | License |
|---|---|---|---|---|
| `docs/design/2026-12-13/photo-print-brand/design.png` | PhotoStore photographic-print mark | PhotoStore project with GPT Image | [Prompt and provenance](docs/design/2026-12-13/photo-print-brand/prompt.md) | MIT OR Apache-2.0 |
| `docs/media/timelapse-demo.gif` | Drawing time-lapse demonstration | PhotoStore project owner | Owner-supplied recording. Resized to 880 pixels wide and accelerated to 2× for the README. | Included with the project owner's authorization |
| `docs/design/2026-12-13/about-dialog/design.png` | About dialog with the PhotoStore mark | PhotoStore project with GPT Image | [Prompt and provenance](docs/design/2026-12-13/about-dialog/prompt.md) | MIT OR Apache-2.0 |
| `docs/design/2026-12-13/video-export-approval/design.png` | Video export replacement approval | PhotoStore project with GPT Image | [Prompt and provenance](docs/design/2026-12-13/video-export-approval/prompt.md) | MIT OR Apache-2.0 |
| `docs/design/2026-12-12/background-from-layer/design.png` | Background From Layer mockup | PhotoStore project with GPT Image | [Prompt and provenance](docs/design/2026-12-12/background-from-layer/prompt.md) | MIT OR Apache-2.0 |
| `docs/design/2026-12-13/document-tabs-ja/design.png` | Document tabs and Japanese layer menu | PhotoStore project with GPT Image | [Prompt and provenance](docs/design/2026-12-13/document-tabs-ja/prompt.md) | MIT OR Apache-2.0 |
| `docs/design/2026-12-13/video-frame-copy/design.png` | Video frame pixel clipboard workflow | PhotoStore project with GPT Image | [Prompt and provenance](docs/design/2026-12-13/video-frame-copy/prompt.md) | MIT OR Apache-2.0 |

Artwork shown in the screenshots (all public domain, via Wikimedia Commons; details in
[`docs/images/SOURCES.md`](docs/images/SOURCES.md)):

| Screenshot | Artwork | Source |
|---|---|---|

## Test data (not committed, not shipped)

`corpus/` is gitignored and no test fixtures are committed to the repository.
`cargo xtask corpus --all` fetches every corpus at the pinned commits in `xtask/src/corpus_pins.rs`
and verifies each file against the sha256 lists in `xtask/*.sha256`, with the upstream licence
next to the files:

| Path (fetched) | Title | Author | Source | License |
|---|---|---|---|---|
| `corpus/photoshop/` (256 PSDs) | Photoshop oracle corpus: smart filters, layer-style effects, type, adjustments in every mode and depth | PhotoCraft contributors (authored with Adobe Photoshop 2026 by a script) | [https://github.com/storytold/photocraft-corpus](https://github.com/storytold/photocraft-corpus) (`photoshop/`, with its generator and README) | MIT OR Apache-2.0 |
| `corpus/psd-tools/` (309 files) | psd-tools test set | Kota Yamaguchi and contributors | [psd-tools `tests/psd_files`](https://github.com/psd-tools/psd-tools/tree/main/tests/psd_files) | MIT, Copyright (c) 2019 Kota Yamaguchi |
| `corpus/psd/` (170 files) | Small selection of the psd-tools and ag-psd test files | Kota Yamaguchi; Agamnentzar | psd-tools (above) and [ag-psd `test/`](https://github.com/Agamnentzar/ag-psd/tree/master/test) | MIT (both) |
| `corpus/heif/` (9 files, 0.1 MB) | HEIC/HEIF test files: `heic-rs/` checkerboards, RGB strips and a grid-tiled photo with EXIF and XMP (synthetic pixels encoded by macOS `sips`, each `.ref.png` Apple's decode); `pillow-heif/` the 10-bit RGBA `RGBA_10__29x100.heif` and its source `RGBA_16__29x100.png` | Thomas Braun (heic-rs); Pillow-Heif contributors | [heic-rs `tests/fixtures`](https://github.com/tbraun96/heic-rs/tree/main/tests/fixtures), [pillow-heif `tests/images`](https://github.com/bigcat88/pillow_heif/tree/master/tests/images) | MIT OR Apache-2.0 (heic-rs); BSD-3-Clause (pillow-heif) |
| `corpus/exr/` (5 files, 2.3 MB) | The deep OpenEXR test images `11`, `42`, `64`, `multivariate` and `objectid.deep.exr` | Contributors to the OpenEXR Project | [openexr `src/test/bin/test_images`](https://github.com/AcademySoftwareFoundation/openexr/tree/main/src/test/bin/test_images) | BSD-3-Clause |
| `corpus/affinity/` (60 files) | Public Affinity documents and PNG references: `vector-art/` (9 documents), `afdesignload/` (9), `jac21/` (2), `asset-store-template/` (1), and `affinity-samples/` (18 CC0 documents plus exported references) | samuel-etver; Nick Beeuwsaert; Jeremy Cantu; DAIKI (eviltwo); satoshoe-dev | [vector-art `simple/`](https://github.com/samuel-etver/vector-art/tree/255f8add3c8f0740196e22bd59502b811b532f0b/simple), [AFDesignLoad `testDesigns/`](https://github.com/NickBeeuwsaert/AFDesignLoad/tree/a18dd50a7079fb861a28835eeefa0d015f03f4a1/testDesigns), [Jac21/Branding `Logos/JC/DesignerFiles/Affinity`](https://github.com/Jac21/Branding/tree/57ae3f45bf4637f6927c0b07de25b922c55f944f/Logos/JC/DesignerFiles/Affinity), [AssetStoreTemplate `AssetStoreTemplate/`](https://github.com/eviltwo/AssetStoreTemplate/tree/f671981ee89d15526285b3cc87b4393d3defe644/AssetStoreTemplate), [affinity-samples](https://github.com/satoshoe-dev/affinity-samples/tree/96aca6bd86bbe7a677f1cf0630bd832d23943be8) | CC0-1.0 (vector-art and affinity-samples); MIT, Copyright (c) 2015 Nick Beeuwsaert; MIT, Copyright (c) 2018 Jeremy Cantu; MIT, Copyright (c) 2024 DAIKI |
| `corpus/pngsuite/` | PngSuite | Willem van Schaik | <http://www.schaik.com/pngsuite/> | Public domain |
| `corpus/pixls/` (7 files, 226 MB) | Real camera raws, one per decode path: Canon PowerShot SX50 HS (CR2 and its DNG conversion), Nikon D3 uncompressed NEF, Sony DSC-RX0 cRAW ARW, Panasonic DC-G9 high-res RW2, Olympus E-1 GRBG ORF, plus the E-5 packed ORF as the documented known-unsupported case. Per file (each CC0, per its database entry): [IMG_4059.CR2](https://raw.pixls.us/data/Canon/PowerShot%20SX50%20HS/IMG_4059.CR2), [CRW_4061.DNG](https://raw.pixls.us/data/Canon/PowerShot%20SX50%20HS/CRW_4061.DNG), [JD1_8203.NEF](https://raw.pixls.us/data/Nikon/D3/JD1_8203.NEF), [DSC00009.ARW](https://raw.pixls.us/data/Sony/DSC-RX0/DSC00009.ARW), [P1000475.RW2](https://raw.pixls.us/data/Panasonic/DC-G9/P1000475.RW2), [E_1__C106743_gredos.ORF](https://raw.pixls.us/data/Olympus/E-1/E_1__C106743_gredos.ORF), [_7061961_copy.ORF](https://raw.pixls.us/data/Olympus/E-5/_7061961_copy.ORF) | The photographers of the pixls.us raw samples database | [raw.pixls.us](https://raw.pixls.us) `data/`, fetched per [xtask/src/corpus_pins.rs](xtask/src/corpus_pins.rs) | CC0 / public domain, per file as linked |

Files copied into `corpus/` by hand (tiff, exr, raw) must be MIT, BSD or CC0.

## Timeline audio output and generated design (2026-11-01)

| Component / asset | Source / creator | Licence / provenance |
| --- | --- | --- |
| CPAL 0.18.2 native audio output, with coreaudio-rs / dasp_sample and platform bindings resolved in Cargo.lock | [RustAudio/CPAL](https://github.com/RustAudio/cpal), its authors and contributors | Apache-2.0; dependency licence notices remain with the Cargo sources and bundled dependency licence records. Original PhotoStore bounded PCM feeder and sample-clock integration. |
| `docs/design/2026-11-01/timeline-completion/workflow.png` | OpenAI built-in GPT Image, generated for this task | Generated design reference; exact prompt and provenance in the adjacent `prompt.json`. No external input images, private artwork or character references. Not a running-app screenshot. |

| `docs/design/2026-11-01/smooth-playback/workflow.png` | Original GPT Image design reference; built-in image_gen, 2026-11-01 | Generated synthetic asset, no third-party artwork or input images | Exact prompt and inspection: sibling `prompt.json`; not a product screenshot or measured performance evidence |

| `docs/design/2026-11-01/layer-workflows/{initial,workflow}.png` | OpenAI built-in GPT Image; synthetic original design and corrected shortcut edit | Generated design reference, not application capture; exact prompts, actual reference array and inspection in adjacent `prompt.json`. Initial variant superseded by user shortcut correction. |
| `docs/design/2026-11-01/canvas-input/workflow.png` | OpenAI built-in GPT Image; synthetic original canvas/pen workflow | Generated reference with no input images/private artwork/known characters; exact prompt and inspection in adjacent `prompt.json`. No native-device verification claim. |
| `docs/design/2026-11-01/timeline-order/workflow.png` | OpenAI built-in GPT Image; synthetic layered media design | No input images/private artwork/characters; exact prompt and inspection in adjacent `prompt.md`. Design reference, not a product screenshot or performance evidence. |

| `docs/design/2026-11-01/compact-4k/workflow.png` | Built-in GPT Image; original synthetic compact timeline and preview workflow | No input images/private artwork/characters. Exact prompt and inspection in adjacent `prompt.md`; design reference, not a native screenshot or measured performance. |

| `docs/design/2026-11-02/interaction-buffering/workflow.png` | OpenAI built-in GPT Image; original synthetic interaction/buffering design | No input images, private artwork or known characters. Exact prompt/inspection in adjacent `prompt.md`; not a product screenshot or responsiveness measurement. |

| `docs/design/2026-11-02/smooth-preview/workflow.png` | Built-in GPT Image; original synthetic smooth preview/input design | No input images, private media or known characters. Exact prompt and inspection in adjacent `prompt.md`; design reference, not a product screenshot or measured performance. |

| `docs/design/2026-11-02/native-playback-volume/{workflow,timeline-duration}.png` | OpenAI built-in GPT Image, original native playback/row gain and timeline duration concepts | No input images, private media or known characters. Exact prompts/inspection in adjacent Markdown records; designs, not product captures or performance proof. |

| `docs/design/2026-11-02/compact-video-preview/workflow.png` | OpenAI built-in GPT Image; original compact video preview/interface workflow concept | No input images, private artwork or known characters. Exact prompt and inspection in adjacent `prompt.md`; design reference, not a product capture or performance measurement. |
| `docs/design/2026-11-21/notebook-view/design.png` | Built-in GPT Image, original editor concept and synthetic watercolor | Project MIT or Apache-2.0 terms. [Prompt and provenance](docs/design/2026-11-21/notebook-view/prompt.md). |
| `docs/screenshots/0.21.1/notebook-{view,pages}.webp` | PhotoStore release UI with an original GPT Image watercolor in a disposable PSD | Project MIT or Apache-2.0 terms. [Capture details and exact artwork prompt](docs/screenshots/0.21.1/evidence.md). |
| `docs/design/2026-11-21/clear-timelapse/design.png` | Built-in GPT Image, synthetic interface concept | Project MIT or Apache-2.0 terms. [Prompt and provenance](docs/design/2026-11-21/clear-timelapse/prompt.md). |
| `docs/design/2026-11-21/video-overwrite/design.png` | Built-in GPT Image, synthetic interface concept | Project MIT or Apache-2.0 terms. [Prompt and provenance](docs/design/2026-11-21/video-overwrite/prompt.md). |
| `docs/design/2026-11-21/video-overwrite/confirmation.png` | Built-in GPT Image, synthetic export confirmation design | Project MIT or Apache-2.0 terms. [Prompt and provenance](docs/design/2026-11-21/video-overwrite/prompt.md). |
| `docs/design/2026-11-21/video-canvas-crop/design.png` | Built-in GPT Image, synthetic linked-video crop design | Project MIT or Apache-2.0 terms. [Prompt and provenance](docs/design/2026-11-21/video-canvas-crop/prompt.md). |
| `docs/design/2026-11-23/timeline-editing/workflow.png` | Built-in GPT Image, original timeline interaction design | Project MIT or Apache-2.0 terms. [Prompt and provenance](docs/design/2026-11-23/timeline-editing/prompt.md). |
| `docs/design/2026-11-23/timeline-tool-priority/workflow.png` | Built-in GPT Image, original tool-switching interaction design | Project MIT or Apache-2.0 terms. [Prompt and provenance](docs/design/2026-11-23/timeline-tool-priority/prompt.md). |
| `docs/design/2026-11-24/window-activation/design.png` | Built-in GPT Image, synthetic mouse and pen interaction design | Project MIT or Apache-2.0 terms. [Prompt and provenance](docs/design/2026-11-24/window-activation/prompt.md). |
