# design-system.md: Colours, type, and components

## Principles

- Premium, calm, and clear. No neon, gradients, glow, floating shapes, or animated mascots.
- Trust is signalled by restraint: hairline borders, generous spacing, one accent colour.
- Every status has an icon and a word. Colour is never the only signal.
- Responsive from a 360px phone upward.

## Colour tokens

Defined once, in one file. Used everywhere. No inline colour values in components.

| Token | Hex | Use | Contrast on canvas |
|---|---|---|---|
| canvas | #F7F4EF | Page background | Base |
| surface | #FFFFFF | Cards, forms, modals | Edge carried by border |
| border | #E4DED5 | Dividers and card edges | Decorative only |
| ink | #1E1D1B | Primary text, header, footer | About 15:1 |
| ink-muted | #6B6660 | Secondary text, captions | About 5.2:1 |
| accent | #6E1F2A | Primary buttons, links, brand mark, focus ring | About 10:1 |
| accent-hover | #5A1822 | Hover and pressed states for accent | Recheck before shipping |
| on-accent | #FFFFFF | Text on accent | About 11:1 on accent |
| verified | #8A6A2E | Verified status | About 4.6:1 on canvas. Always with the word "Verified" and an icon |
| error | #B42318 | Errors | About 6:1 on canvas. Always with an icon and text |

Do not use the verified gold for body text or large areas. Do not use the accent for errors.

## Type

- Headings: a distinctive sans-serif, chosen once and loaded from one source.
- Body: a neutral, highly readable sans-serif.
- Numbers in tables and metric cards use tabular figures so columns align.
- Body text is at least 16px. Line length is capped for readability.

## Spacing and layout

- 8px grid.
- Breakpoints: phone below 640px, tablet from 640px, desktop from 1024px.
- Mobile: bottom navigation. Desktop: side navigation.
- Cards: 1 column on phone, 2 on tablet, 3 on desktop.

## Event card

- Fixed-ratio cover image. Real photos from organisers only. No generated or stock 3D art.
- Event type tag (hackathon, cultural, other).
- Title, date, and venue.
- Sponsorship status line: "Open for sponsorship" or "Sponsored by [name]".
- Thin progress bar for committed sponsorship, when applicable.
- Hover: slight lift and a sharper border. No looping animation.

## Metric and trust components

- Metric cards show the number, the label, and the last-updated time.
- A verified figure shows the "Verified" label with an icon.
- A self-reported figure shows the grey outline and the label "Self-reported by organiser, not verified by the platform".
- A hidden metric shows the label "Hidden by organiser".
- A not-applicable metric shows "Not applicable", never zero.

## Scanner screen

- Large touch targets, at least 44px.
- Camera view first. Member list appears after a valid scan.
- Checkboxes are large and labelled with the full name.
- A clear result banner: checked in, already scanned, not valid, or served.
- A visible pending-sync count when offline.

## Forms

- Every field has a visible label. Placeholder text is never the only label.
- Errors appear next to the field, with an icon and a sentence.
- Required fields are marked with text, not colour alone.

## Motion

- Motion only to explain a change: a new entry in a log, or a state change.
- Respect the reduced-motion setting.
- No autoplay, no parallax, no looping animation.

## Accessibility

- Text contrast at least 4.5:1 against its background. Large text and interface components at least 3:1.
- Visible focus ring on every interactive element, using the accent colour.
- Full keyboard navigation.
- Test each palette pair after any change, including hover states.

## Dark mode

Not in stage 1. When added, define a separate, contrast-checked palette. Do not invert the light palette automatically.

## Avoid

- Glassmorphism, gradient text, neon glow, emoji-heavy copy, and generic AI-style illustrations.
- More than one accent colour.
- Using red-like colours for anything other than errors.

## Development tools

### 21st.dev MCP connector
- Status: Not available in this session
- The MCP server `mcp__plugin_21st__check` was not available, indicating the 21st.dev connector is not configured or installed.
- No UI components were generated from 21st.dev catalog.