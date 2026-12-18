# flemmote design system

> *flemme* (FR, informal): the feeling of not being bothered to do something.
> flemmote turns a long video into a short summary with timestamped notes. It lets you skip the ads, the lengthy intro and everything you don't need.

This document covers the browser extension popup, any in-page UI, the docs site and the CLI's terminal output.

---

## 1. Personality

| We are | We are not |
|---|---|
| Fast and to the point | Wordy, or cute at the cost of clarity |
| Calm: soft night colours, slow motion | Loud, flashy, notification-happy |

**Principles**

1. **The summary is the product.** Chrome (headers, buttons) stays quiet so the notes stand out.
2. **Timestamps are first-class.** Every claim links back to a moment in the video.
3. **Lazy for the user.** One click to summarise, one click to export. Defaults should be right.

---

## 2. Logo

### Files

| File | Use |
|---|---|
| `logo/flemmote-mark.svg` | Main mark, ≥ 64 px |
| `logo/flemmote-mark-small.svg` | 24–63 px: no stars or mouth, heavier strokes |
| `logo/flemmote-mark-16.svg` | Below 24 px: triangle, hat and pompom only |
| `logo/flemmote-wordmark-light.svg` / `-dark.svg` | Wordmark alone, outlined (no font needed) |
| `logo/flemmote-lockup-light.svg` / `-dark.svg` | Mark + wordmark. On dark backgrounds the tile is lifted to `#2E2944` so it stays visible |
| `logo/flemmote-social.svg`, `social-preview.png` | GitHub social preview (1280 × 640) |
| `icons/icon-{16,32,48,128}.png` | Extension `manifest.json` icons |
| `icons/icon-512.png` | Store listing, README |
| `icons/favicon.ico` | Docs site (16/32/48) |

```json
"icons": {
  "16": "icons/icon-16.png",
  "32": "icons/icon-32.png",
  "48": "icons/icon-48.png",
  "128": "icons/icon-128.png"
},
"action": {
  "default_icon": { "16": "icons/icon-16.png", "32": "icons/icon-32.png" }
}
```

### Rules

- **Clear space:** at least the pompom's diameter × 2 (≈ 10 % of the mark's width) on every side.
- **Wordmark colours:** `flem` is always Flem orange `#FF5A3C`. `mote` is Ink on light backgrounds and white on dark ones.
- Flem orange on white is 3.1:1. That's fine at the wordmark's size, but **never use it for body text** (see §3).
- Don't recolour the hat, rotate the mark, put it on a busy photo, or set the wordmark in another font.

---

## 3. Colour

### Brand palette

| Token | Hex | Role |
|---|---|---|
| `ink` | `#1F1B2E` | Night sky. Primary text on light, background on dark |
| `sun` | `#FFD23F` | The play button. Primary actions, highlights |
| `flem` | `#FF5A3C` | Wordmark, brand accents, large display text only |
| `peri` | `#8C9BFF` | Nightcap. Timestamps, selection, secondary accents |
| `indigo` | `#5563E8` | Hat brim. Focus rings, links on dark surfaces |
| `mint` | `#7FDBB6` | Success, "done" states |
| `mist` | `#ECE9F5` | Soft lavender panels |

### Semantic tokens

| Token | Light | Dark | Use |
|---|---|---|---|
| `--fm-bg` | `#FFFFFF` | `#1F1B2E` | Page / popup background |
| `--fm-surface` | `#F4F2EE` | `#2A2540` | Cards, input fills |
| `--fm-surface-2` | `#ECE9F5` | `#352F4F` | Selected rows, timestamp chips, summary panel |
| `--fm-border` | `#D9D4CB` | `#4A4366` | Dividers, input outlines |
| `--fm-text` | `#1F1B2E` | `#F6F4FB` | Body text |
| `--fm-text-muted` | `#4B4558` | `#B9B3CC` | Secondary text, metadata |
| `--fm-text-subtle` | `#6E6880` | `#B9B3CC` | Placeholders, captions (≥ 12 px) |
| `--fm-primary` | `#FFD23F` | `#FFD23F` | Primary button fill |
| `--fm-on-primary` | `#1F1B2E` | `#1F1B2E` | Text on primary |
| `--fm-link` | `#4351D6` | `#A9B4FF` | Links, timestamp text |
| `--fm-timestamp-bg` | `#E4E8FF` | `#352F4F` | Timestamp chip fill |
| `--fm-focus` | `#5563E8` | `#A9B4FF` | 2 px focus ring |
| `--fm-success` | `#1E7A57` | `#7FDBB6` | Success text and icons |
| `--fm-danger` | `#C8321A` | `#FF8A7A` | Errors, destructive actions |
| `--fm-brand` | `#FF5A3C` | `#FF6B5B` | Wordmark, ≥ 24 px display accents |

### Checked contrast (WCAG 2.x)

| Pair | Ratio | |
|---|---|---|
| text on bg (light / dark) | 16.7 / 15.4 | AAA |
| text-muted on surface (light / dark) | 8.2 / 7.2 | AAA |
| text-subtle on surface (light) | 4.75 | AA |
| on-primary on primary | 11.6 | AAA |
| link on bg (light / dark) | 6.2 / 8.5 | AA / AAA |
| link on timestamp-bg (light / dark) | 5.1 / 6.4 | AA |
| danger on bg (light) / on surface (dark) | 5.4 / 6.4 | AA |
| success on bg (light) / on surface (dark) | 5.3 / 8.8 | AA / AAA |
| brand on bg (light / dark) | 3.1 / 6.0 | Large text only on light |

Borders (1.5:1) are decorative. Inputs also need a visible label and a focus ring, so meaning never depends on the border alone.

---

## 4. Typography

| Role | Family | Notes |
|---|---|---|
| Display | **Fredoka** 600 | Wordmark, popup title, empty-state headlines. Never for body text |
| UI and body | **DM Sans** 400 / 500 | Everything else |
| Timestamps and code | **DM Mono** 500 | `12:34`, CLI flags, file paths. Tabular, so timestamps line up |

**Bundle the fonts with the extension** (e.g. `@fontsource/fredoka`, `@fontsource/dm-sans`, `@fontsource/dm-mono`). Don't load them from Google Fonts: it trips the extension's CSP and leaks the user's browsing to a third party. Latin subsets only, `font-display: swap`.

### Scale (popup, 1 rem = 16 px)

| Token | Size / line-height | Weight | Use |
|---|---|---|---|
| `display` | 24 / 28 | Fredoka 600 | Popup title, empty-state headline |
| `title` | 18 / 24 | DM Sans 500 | Section headers ("Summary", "Notes") |
| `body` | 14 / 21 | DM Sans 400 | Summary text, note text |
| `body-strong` | 14 / 21 | DM Sans 500 | Buttons, labels |
| `caption` | 12 / 16 | DM Sans 400 | Metadata (video length, model, word count) |
| `mono` | 13 / 20 | DM Mono 500 | Timestamps |

Keep summary lines to 60–70 characters. The popup's content width does that at 14 px.

---

## 5. Space, shape, depth

- **Spacing** (4 px base): `2xs 4` · `xs 8` · `sm 12` · `md 16` · `lg 24` · `xl 32` · `2xl 48`
- **Radius:** `sm 6` (chips, inputs) · `md 12` (buttons, cards) · `lg 20` (popup panels, sheets) · `full` (toggles, avatar-like icons). The rounded shapes echo the mark's 28/120 tile radius.
- **Elevation:** keep it flat. One shadow for floating things (menus, toasts):
  `0 8px 24px rgba(31, 27, 46, 0.18)`. On dark backgrounds, lift with `--fm-surface-2` instead of a shadow.
- **Popup size:** 380 px wide. Height grows with content, up to 600 px, then the notes list scrolls.

---

## 6. Iconography

- **Lucide**, 2 px stroke, round caps and joins, 16 px in dense rows and 20 px elsewhere. It matches the rounded strokes in the mark.
- `currentColor` only. Icon-only buttons need an `aria-label`.
- Suggested icons: `sparkles` (summarise), `clock` (timestamp), `copy`, `download`, `notebook-pen` (export to PKMS), `settings`, `moon` (sleep and loading states).
- No emoji in the UI. The mascot does that job.

---

## 7. Motion

The brand is sleepy, so motion is **slow and soft**:

- Default transition `200ms cubic-bezier(0.3, 0, 0.2, 1)`. Panels open at `280ms`.
- **Loading = snoozing:** while a summary is generated, the mascot's "z"s float up and fade (1.6 s loop) and the triangle breathes (scale 1 → 1.03). Don't use a spinner.
- Skeleton lines shimmer slowly (2 s) in `--fm-surface-2`.
- Under `prefers-reduced-motion: reduce`, show the static mark with the text "Snoozing through the video…" and no animation.

---

### 8. Components

### 8.1 Buttons

| Variant | Fill | Text | Use |
|---|---|---|---|
| Primary | `--fm-primary` | `--fm-on-primary` | One per view: "Summarise", "Export" |
| Secondary | `--fm-surface` | `--fm-text` | "Copy markdown", "Regenerate" |
| Ghost | transparent | `--fm-link` | Inline actions, "Show transcript" |
| Danger | transparent, `--fm-danger` text | | "Clear cache" |

Height 40 px (32 px compact), radius `md`, `body-strong`, 16 px horizontal padding. Hover darkens the fill 6 %. Pressed nudges 1 px down. Focus shows a 2 px `--fm-focus` ring with a 2 px offset. Disabled uses 45 % opacity.

### 8.2 Timestamp chip

The signature component. Clicking it seeks the video to that moment.

- `mono` text in `--fm-link` on `--fm-timestamp-bg`, radius `sm`, padding `2px 6px`.
- Format: `m:ss` under an hour and `h:mm:ss` from an hour up. Never pad the minutes (`4:12`, not `04:12`).
- It's a real `<button>`, labelled e.g. `aria-label="Jump to 4 minutes 12 seconds"`.
- Hover: fill shifts to `peri` and text to `ink`.

### 8.3 Note row

`[chip] Note text` with 8 px between them. The text wraps under itself, not under the chip. Rows have 8 px vertical padding and a divider. Hover shows `--fm-surface`. If the note maps to a chapter, show the chapter name in `caption` above the group.

### 8.4 Settings

A simple list of rows: label on the left, control on the right. Toggles are 36 × 20, radius full, `sun` when on. Groups: *Output* (PKMS format, timestamp link style, note density: "Bare minimum / Normal / I'm feeling productive"), *Model / API*, *About*.

### 8.5 States

| State | Visual | Copy |
|---|---|---|
| Not a video page | Mark (asleep), centred | "Nothing to watch here. Open a YouTube video and try again." |
| Ready | Primary button | "Summarise this video" |
| Loading | Snoozing animation + skeleton | "Snoozing through the video so you don't have to…" |
| Done | Summary + notes | (Toast) "Done. You just saved 38 minutes." |
| No subtitles | Mark, muted | "No subtitles on this one. Even we can't be that lazy." |
| Error | `--fm-danger` icon + retry | "Something went wrong. Try again?" with the error detail in a disclosure |

Compute "you saved X minutes" as the video length minus an estimated reading time. Leave it out if the result is under 2 minutes.

### 8.6 Toast

Bottom of the popup, 12 px from the edges, `--fm-surface-2` fill plus the floating shadow, radius `md`. Shown for 3 s, longer if it holds an action. Announced via `role="status"`.

---

## 9. Implementation tokens

```css
:root {
  /* brand */
  --fm-ink: #1F1B2E;  --fm-sun: #FFD23F;  --fm-flem: #FF5A3C;
  --fm-peri: #8C9BFF; --fm-indigo: #5563E8; --fm-mint: #7FDBB6; --fm-mist: #ECE9F5;

  /* semantic: light */
  --fm-bg: #FFFFFF;           --fm-surface: #F4F2EE;     --fm-surface-2: #ECE9F5;
  --fm-border: #D9D4CB;       --fm-text: #1F1B2E;        --fm-text-muted: #4B4558;
  --fm-text-subtle: #6E6880;  --fm-primary: #FFD23F;     --fm-on-primary: #1F1B2E;
  --fm-link: #4351D6;         --fm-timestamp-bg: #E4E8FF; --fm-focus: #5563E8;
  --fm-success: #1E7A57;      --fm-danger: #C8321A;      --fm-brand: #FF5A3C;

  /* type */
  --fm-font-display: "Fredoka", ui-rounded, system-ui, sans-serif;
  --fm-font-body: "DM Sans", system-ui, sans-serif;
  --fm-font-mono: "DM Mono", ui-monospace, monospace;

  /* space and shape */
  --fm-space-2xs: 4px; --fm-space-xs: 8px; --fm-space-sm: 12px; --fm-space-md: 16px;
  --fm-space-lg: 24px; --fm-space-xl: 32px; --fm-space-2xl: 48px;
  --fm-radius-sm: 6px; --fm-radius-md: 12px; --fm-radius-lg: 20px; --fm-radius-full: 999px;
  --fm-shadow-float: 0 8px 24px rgba(31, 27, 46, 0.18);

  /* motion */
  --fm-ease: cubic-bezier(0.3, 0, 0.2, 1);
  --fm-dur-fast: 200ms; --fm-dur-panel: 280ms;
}

@media (prefers-color-scheme: dark) {
  :root {
    --fm-bg: #1F1B2E;           --fm-surface: #2A2540;     --fm-surface-2: #352F4F;
    --fm-border: #4A4366;       --fm-text: #F6F4FB;        --fm-text-muted: #B9B3CC;
    --fm-text-subtle: #B9B3CC;  --fm-link: #A9B4FF;        --fm-timestamp-bg: #352F4F;
    --fm-focus: #A9B4FF;        --fm-success: #7FDBB6;     --fm-danger: #FF8A7A;
    --fm-brand: #FF6B5B;
  }
}

@media (prefers-reduced-motion: reduce) {
  :root { --fm-dur-fast: 0ms; --fm-dur-panel: 0ms; }
}
```

---

## 10. Licences

- Fredoka, DM Sans, DM Mono: SIL Open Font License 1.1. Bundling them in the extension is fine; include the OFL text.
- Lucide: ISC.
- The logo and mascot are original to this project.
