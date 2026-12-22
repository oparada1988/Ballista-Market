# Ballista Wallpaper Pack Template (Zero Code Required)

Publish static (`.png`, `.jpg`, `.webp`) and animated (`.webp`, `.apng`, `.gif`) Stream Deck wallpaper packs directly to **Ballista Store → Icons & Wallpapers**.

## Supported Targets (`"target"`)
- `"full_deck"` — Spans keys + touchscreen strip (recommended `1200×720` or `1920×1080`)
- `"keys_only"` — Button grid only (recommended `1200×600` or `960×480`)
- `"touch_strip"` — Panoramic touchscreen strip (`800×100` for Stream Deck +, `1200×100` for Stream Deck + XL)

## Tips
- Prefer **Animated `.webp`** or **`.apng`** over `.gif` for smooth gradients and glows with zero palette banding.
- Include a lightweight static PNG `"thumbnail"` (`320×180` or `400×50`) for every animated wallpaper so Ballista's Wallpaper Picker loads instantaneously.
