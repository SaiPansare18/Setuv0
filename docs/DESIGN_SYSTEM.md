# Setuva Design System

Status: foundation (Iteration 3A). Tokens live in apps/web/app/globals.css.

## Principles
- Premium, editorial, distinctive. Not a generic SaaS look.
- The bridge between organizers and sponsors is the central metaphor.
- Usability and performance outrank spectacle.

## Fonts
- Display: Fraunces (headings). Licence: SIL Open Font License.
- Text: Instrument Sans. Licence: SIL Open Font License.
- Mono: Geist Mono (code only).
- Loaded with next/font, self-hosted, no remote hotlinking.

## Palette (raw)
| Token | Value | Use |
|---|---|---|
| wine-950 | #24090f | Darkest surfaces, hero backdrop |
| wine-900 | #3a0f1b | Dark sections |
| burgundy-700 | #5e1a2e | Primary |
| burgundy-500 | #8a2c45 | Focus ring, hover |
| burgundy-300 | #c98a9a | Soft accents on dark |
| ivory-50 | #fbf8f3 | Cards |
| ivory-100 | #f6f1ea | Page background |
| ivory-200 | #ebe3d8 | Secondary surfaces |
| charcoal-900 | #1f1d1c | Body text |
| charcoal-700 | #3b3735 | Secondary text on light |
| stone-500 | #6b645e | Muted text |
| stone-300 | #b9b1a8 | Borders |
| brass-500 | #b08d57 | Metallic accent |
| brass-300 | #d4b98a | Light metallic accent |

## Semantic tokens
background, foreground, card, primary, secondary, muted, accent, border, input, ring, destructive. Components use these only. Raw palette values are used inside globals.css and for deliberate art direction.

## Rules
- No hardcoded colours, font sizes or durations in components.
- Brass fails AA contrast as text on ivory. Use it for borders, icons and large decorative accents only.
- Verify contrast for every new text and background pair (AA: 4.5 to 1 for body text, 3 to 1 for large text).
- Motion tokens: ease-setuva, duration-fast 150ms, duration-base 300ms, duration-slow 700ms.
- 3D only in the hero and at most one more section. Static fallback always. Respect reduced motion.
- Light theme only for now. A dark theme is a later decision.

## Components
Base: Button, Card, Badge (shadcn, Radix, restyled through tokens).

## Component register
| Component | Source | Licence | Adapted |
|---|---|---|---|
| Button, Card, Badge | shadcn/ui | MIT | Styled via Setuva tokens |

## Review page
/design shows the palette, type scale and components. It is temporary and is removed before launch.
