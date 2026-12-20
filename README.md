<p align="center">
  <img src="assets/app-icon/hicolor/128x128/apps/ai.photostore.app.png" width="112" height="112" alt="PhotoStore logo showing two overlapping photographic prints">
</p>

<h1 align="center">PhotoStore</h1>

PhotoStore is a Rust-native photo and image editor with an integrated video timeline and pen tablet support. Built on [PhotoCraft](https://github.com/storytold/photocraft), it extends the original editor with video editing, drawing time-lapse, and Notebook View for layered PSDs. The PhotoStore maintainer has tested tablet input on a Wacom Cintiq 24.

## Custom features

### Draw and edit with Codex or Claude Code

Install the CLI from the [release](https://github.com/akiyamasho/PhotoStore/releases/tag/v0.22.1) on your PATH. Then paste this into Codex or Claude Code in a folder where you want to create artwork.

> Run `photostore-cli skill`, then read the drawing, plans and timelapse topics. Draw a breaking wave at sunset on a new canvas, starting with a pressure sketch. Put the ink, water and spray on separate editable layers. Record the canvas edits and save a .pcraft project, a PNG preview and a replay. Use new file names.

[Connect to an open document or a scoped MCP session](docs/agents/guide.md) · [Run a local plan](docs/agents/plans.md) · [Inspect notes and selections](docs/agents/context.md) · [Feature comparison](docs/research/2026-12-19-agent-workflows.md)

| Breakwater · 44 recorded canvas states | Impact · 21 drawings over 45 frames |
| --- | --- |
| ![Pressure sketch turning into a layered ocean scene](docs/media/agents-0.22.0/breakwater.gif) | ![A meteor accelerates and bursts over a moonlit ridge](docs/media/agents-0.22.0/impact.gif) |
| [Speedpaint plan](examples/agents/breakwater.jsonl) · Opt-in recording | [Exposure plan](examples/agents/impact.jsonl) · 24 fps timeline |

The [example plans](examples/agents/README.md) are editable JSON Lines. Run one command per plan. Each pass can draw many marks, use layer IDs returned by earlier steps, and leave the project ready for manual changes.

[Draw editable paths](docs/agents/drawing.md) · [Time a sakuga sequence](docs/agents/sakuga.md) · [Cut video](docs/agents/video.md) · [Export a speedpaint](docs/agents/timelapse.md)

The [two-shot cut](examples/agents/cut.jsonl) uses these examples as linked movies. PhotoStore trims each to 36 frames. The strip shows frames 30, 36 and 54 of the [rendered MP4](docs/media/agents-0.22.0/cut.mp4). [How the examples were made](docs/media/agents-0.22.0/README.md)

![Three frames across the cut from the wave to the meteor](docs/media/agents-0.22.0/cut.png)

### Video editing

Mix video, still images, and audio in one timeline. Trim, reorder, and snap clips, animate layer properties with keyframes, then render from the original footage. You can also copy a pixel selection directly from the video frame at the playhead. [Timeline controls](docs/releases/0.21.10.md) · [Clip snapping](docs/releases/0.21.11.md)

![PhotoStore video timeline with Position and Opacity keyframes](docs/screenshots/0.16.0/video-position-opacity.webp)

### Drawing time-lapse

Enable **Record canvas actions** when creating a document. PhotoStore captures committed artwork edits so you can replay, export, or clear the recording from **Actions → Video**. The clip below shows a storyboard taking shape at 2× speed. [Recording guide](docs/action-recording.md)

![Looping drawing time-lapse showing a handwritten plan turn into a three-panel storyboard](docs/media/timelapse-demo.gif)

### Notebook View

Open a layered PSD and choose **View → Notebook** to work through it one page at a time. Each top-level layer or group becomes a page. The **Pages** dialog lets you find and reorder pages while retaining the editable PSD layer structure. [Notebook View screenshots and release notes](https://github.com/akiyamasho/PhotoStore/releases/tag/v0.21.1)

![Notebook View showing a layered PSD as pages](docs/screenshots/0.21.1/notebook-view.webp)

### Generative Fill

Select an area and choose **Edit → Generative Fill…** to generate a change on a separate undoable layer. Configure Local Codex or a custom provider in **Preferences → Generative Fill**. [Setup and adapter guide](docs/generative-fill.md)

![A sailboat inserted into the selected area with Generative Fill](docs/screenshots/0.17.1/generative-fill-result.png)

## Install and run

[Download PhotoStore 0.22.1 for Apple Silicon](https://github.com/akiyamasho/PhotoStore/releases/tag/v0.22.1) · [Release notes](docs/releases/0.22.1.md)

The macOS app and CLI use PhotoStore's local release signing certificate. From the app, choose **Help → Check for Updates…** to check for stable releases using your authenticated GitHub CLI. [In-app update setup](docs/app-updates.md)

On Windows, check the [GitHub release page](https://github.com/akiyamasho/PhotoStore/releases)
for a matching `windows-x64`, `windows-x86` or `windows-arm64` asset. Run the MSI for a normal
installation, or extract the entire portable ZIP and open `photostore.exe` to keep settings beside
the app. Release assets vary by version. When no matching asset is listed, use the
[Windows source build instructions](docs/development.md#windows-source-builds). See the
[Windows packaging procedure](docs/releasing.md#windows-release-artifacts) to build an MSI and ZIP.

To build and run from source on macOS or Linux, use Rust stable 1.95 or newer and run these commands
from the repository root.

```sh
CARGO_BUILD_JOBS=1 cargo build --release --locked -p photostore -p photostore-cli
./target/release/photostore
./target/release/photostore-cli --help
```

To install the binaries into Cargo's bin directory, use:

```sh
CARGO_BUILD_JOBS=1 cargo install --path apps/photostore --bin photostore --locked
CARGO_BUILD_JOBS=1 cargo install --path apps/photostore-cli --bin photostore-cli --locked
```

## Contribute

Start with the repository's root [AGENTS.md](AGENTS.md) for architecture, design, validation, and release rules. See the [contributor guide](docs/contributing.md), [development setup](docs/development.md), and [release procedure](docs/releasing.md).

- Report a problem with the steps to reproduce it, the expected and actual behavior, and your PhotoStore version and OS. For pen or tablet issues, include the device and driver version if available. [PhotoStore issues](https://github.com/akiyamasho/PhotoStore/issues)
- Keep original authorship and license notices when modifying assets or code inherited from PhotoCraft. [NOTICE](NOTICE) · [Attribution](ATTRIBUTION.md) · [MIT](LICENSE-MIT) · [Apache-2.0](LICENSE-APACHE)

### Optional artist skill for Codex and Claude Code

The [PhotoStore Artist skill](docs/agent-skills/photostore-artist/SKILL.md) works with the installed CLI or an existing MCP connection. To make it discoverable in this project, copy it into the project folder for the client you use. These commands keep existing files. Start a new client session afterward.

```sh
# Codex
mkdir -p .agents/skills
cp -Rn docs/agent-skills/photostore-artist .agents/skills/

# Claude Code
mkdir -p .claude/skills
cp -Rn docs/agent-skills/photostore-artist .claude/skills/
```

### Set up Codex for development

Open your PhotoStore checkout as the Codex project. Start the session from the repository root so Codex can load the checked-in [AGENTS.md](AGENTS.md). [Codex project instructions](https://learn.chatgpt.com/docs/agent-configuration/agents-md)

To make the PhotoStore workflows available in that checkout, copy their folders into the project skills directory. The command preserves any existing local skill files. Start a new session and use the skill picker or the skill name in your request. [Codex skills](https://learn.chatgpt.com/docs/build-skills)

```sh
mkdir -p .agents/skills
cp -Rn docs/agent-skills/. .agents/skills/
```

- [`$photostore-bug-report`](docs/agent-skills/photostore-bug-report/SKILL.md) checks for duplicates and files an authorized GitHub issue with reproduction details and a design handoff when needed.
- [`$photostore-bugfix`](docs/agent-skills/photostore-bugfix/SKILL.md) takes a known issue through the fix and follows the repository's release procedure when release delivery is in scope.
