# PhotoStore app icon

The mark shows two overlapping photographic prints. The front print frames a coral hill and a
gold sun. The same icon appears in the application and distribution packages.

## Provenance

The canonical source bitmap, `photostore-1024.png`, was resized from the approved GPT Image design.
The SVG wrappers embed that bitmap for use from any packaging directory. See the [design and
provenance](../../docs/design/2026-12-13/photo-print-brand/prompt.md) and the [asset license](LICENSE.txt).

## Files

- `photostore.svg`: canonical SVG wrapper around the source bitmap.
- `photostore-small.svg`: compact SVG wrapper; also the hicolor scalable icon.
- `photostore-1024.png`: 1024 px render on the macOS grid.
- `photostore.icns`: macOS bundle icon (`CFBundleIconFile`).
- `photostore.ico`: Windows icon, 16–256 px, embedded in the `.exe` by `apps/photostore/build.rs`.
- `hicolor/<size>/apps/ai.photostore.app.png` (16–512) and `hicolor/scalable/...svg`:
  Linux icon theme.

The app also sets the window icon and Wayland app ID at runtime (`apps/photostore/src/app_icon.rs`,
`main.rs`). On Windows the taskbar shows the icon of the Start Menu shortcut that launches the
exe, so the MSI's `<Icon Id>` keeps the `.exe` extension (ICE50); `app_icon.rs` documents the
details and tests the `.ico` sizes and the WiX icon references.

## Regenerate

Run `packaging/icons.sh` after replacing the canonical source bitmap. It rewrites the self-contained
SVG wrappers, uses `resvg` or `rsvg-convert` for raster derivatives, Python's standard library for ICO,
and `iconutil` when available for ICNS. Committed derived formats remain usable without regeneration.
