# Setuva Design System

Status: Nivanth-inspired visual direction, approved for the presentation build.
Tokens live in apps/web/app/globals.css. Components use semantic tokens only.

## Visual reference
Reference site: nivanth.com (layout, motion and mood only). Setuva content is ours.

- Background: warm light grey (#F3F2F0). White cards.
- Primary: violet (#6A4CFF). Hover and focus: #8B6DFF.
- Soft accent: lavender (#D9D2FF) for shapes and glow.
- Text: near-black charcoal (#17171C). Muted text (#6B6B74).
- Live/status: green (#22C55E), used only as a dot.

## Fonts
- Display: Bebas Neue. Headlines, uppercase, one weight (400).
- Text: DM Sans. Body, buttons, forms.
- Mono: JetBrains Mono. Labels, status pills, footer meta.
- All loaded with next/font, self-hosted. SIL Open Font License.

## Layout
- Floating pill header, sticky, with backdrop blur.
- Hero: three-line headline (solid, outlined, solid), status pill, one primary and one outline button.
- Sections separated by generous whitespace. Cards with rounded corners and soft shadow.

## Motion
- Scroll reveal: fade and rise, 700ms, ease-setuva.
- Floating shapes: 6s gentle float. Disabled under reduced motion.
- Hover: small lift and colour shift on buttons and cards.
- Every motion needs a purpose. Reduced motion always shows static content.

## Logo
- Mark: violet arc, charcoal check, violet bar. File: apps/web/public/logo-mark.svg.
- Replace the file with the official mark when available. Keep the same path.

## Rules
- No hardcoded colours, fonts or durations in components.
- Violet text on light backgrounds must stay AA (4.5:1). Violet buttons use white text.
- Lavender and green are never used for body text.
- Content is Setuva's own. Never copy Nivanth wording, names or statistics.
- No fake statistics, testimonials or logos on the public site.
- 3D only in the hero. Static fallback always.

## Component register
| Component | Source | Licence | Adapted |
|---|---|---|---|
| Button, Card, Badge | shadcn/ui (Radix) | MIT | Restyled through tokens |
| Header pill, hero, reveal | Written for Setuva | Project | Inspired by reference layout |

## Review page
/design is temporary and is removed before launch.
