# Setuva design brief

Direction for the public site. This document proposes; it does not install fonts, add dependencies, or define production tokens. Exact color values are chosen later, in the token layer, and only after contrast is checked.

The 3D and motion rules that implement this direction live in the `3d-web-design` skill. Borrowed UI is recorded in `docs/COMPONENT_SOURCING.md`. Review against `docs/DESIGN_REVIEW_CHECKLIST.md`.

## Brand

Setuva is a bridge between **event organizers** and **sponsors**.

The product is a sponsorship discovery and partnership marketplace. In version 1 the organizer discovers a sponsor and sends the request. The sponsor receives it and responds. Visual and written decisions support that one direction of travel.

The brand should feel like a premium, distinctive technology product: composed, architectural, and specific. It should not look like a generic generated SaaS template.

## Palette direction

Use a small set of roles. Do not invent extra accent colors for decoration.

| Role | Direction |
|---|---|
| Ground | Deep burgundy and wine. The dominant dark field. |
| Paper | Warm off-white. Primary reading surface. |
| Ink | Charcoal for text on paper. Off-white for text on burgundy. |
| Quiet structure | Muted neutrals for borders, secondary text, and section breaks. |
| Metal | Restrained metallic accents. Used rarely, on the bridge and small marks, never as a full background. |

Burgundy is a brand color, not a default button color. Large areas of wine need verified text contrast. Metallic accents stay subordinate to the bridge metaphor. No repeated gradient washes, and no palette that could belong to any other startup.

Semantic roles (surface, text, accent, border, success, warning, danger) sit on top of this palette when tokens are created. Components reference tokens only.

## Typography direction

Editorial and sophisticated. One display face and one text face, a clear size scale, and few weights. Load later with `next/font`. Nothing below is installed, and none of these pairings is chosen until it is explicitly approved.

All three pairings are under the SIL Open Font License 1.1. That licence allows use, embedding, and modification. Font files may not be sold on their own, and the copyright notice and licence travel with the files. Reserved font names, where noted, may not be used on modified versions without permission.

### 1. Newsreader + Public Sans (proposed default)

- **Newsreader** (display). Production Type, for Google Fonts. Copyright 2020 The Newsreader Project Authors. SIL OFL 1.1. A contemporary text serif with an optical-size axis, so headlines can be sharp and bookish without a separate display family. It reads as editorial rather than as a default UI serif.
- **Public Sans** (text and UI). USWDS / Public Sans project authors. Copyright 2015 The Public Sans Project Authors. SIL OFL 1.1. A plain grotesque with a high x-height, built for interface text. It stays quiet next to Newsreader.
- **Why this pair.** The serif carries the literary, composed tone. The sans keeps forms, navigation, and small type functional. Optical sizing gives hierarchy without a third family.
- **Watch.** Do not set Newsreader so light that it fails on burgundy. Body copy stays in Public Sans.

### 2. Fraunces + Source Sans 3

- **Fraunces** (display). Undercase Type (Phaedra Charles and Flavia Zimbardi). Copyright 2018 The Fraunces Project Authors. SIL OFL 1.1. A soft old-style serif. Distinctive, and clearly not Inter or a system sans.
- **Source Sans 3** (text and UI). Paul D. Hunt, Adobe. Copyright 2010–2020 Adobe, with reserved font name "Source". SIL OFL 1.1. A neutral, highly readable UI sans.
- **Why this pair.** Fraunces is the most characterful of the three display options and reinforces a crafted, non-template brand. Source Sans 3 is a proven interface face.
- **Watch.** Fraunces has a "wonk" axis. Keep settings restrained so headlines stay sophisticated rather than playful. Do not rename a modified Source file in a way that uses the reserved name.

### 3. Cormorant Garamond + IBM Plex Sans

- **Cormorant Garamond** (display only). Christian Thalmann / Cormorant project. Copyright 2015 The Cormorant Project Authors. SIL OFL 1.1. A high-contrast Garalde with literary, architectural elegance.
- **IBM Plex Sans** (text and UI). IBM. Copyright 2017 IBM Corp., with reserved font name "Plex". SIL OFL 1.1. A precise grotesque that keeps the product feeling like software, not a magazine.
- **Why this pair.** Strong contrast between a classical headline and a technical text face. Fits the architectural layout direction.
- **Watch.** Cormorant's thin hairlines fail at small sizes and can disappear on burgundy. Display sizes only, and only after contrast is checked. Do not use the reserved name "Plex" on a modified font.

## Layout

- Intentional whitespace. Sections breathe. Hierarchy comes from scale, alignment, and the burgundy/paper contrast, not from filling every region.
- Architectural and geometric elements: rules, frames, aligned blocks, and the bridge as a structure. Geometry should feel built, not decorative.
- Vary section structure. Do not stack identical card grids.
- The page must still read as a complete explanation of Setuva when motion and 3D are absent.

## Avoid

- A generic SaaS look: interchangeable hero, three feature cards, logo cloud, gradient orbs, and a default component theme left unstyled.
- Repeated gradient backgrounds.
- Heavy glassmorphism.
- Random floating objects.
- Animation that does not guide attention, show a state change, or reinforce the bridge.
- Library demos pasted in unadapted. See `docs/COMPONENT_SOURCING.md`.
