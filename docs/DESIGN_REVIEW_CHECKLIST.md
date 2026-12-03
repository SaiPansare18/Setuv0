# Design review checklist

Use this before calling public-site design work done. Record pass, fail, or not applicable for each item, with the evidence (viewport, tool, or measurement). A screenshot of the happy path is not a review.

Related rules: `3d-web-design`, `docs/DESIGN_BRIEF.md`, `docs/COMPONENT_SOURCING.md`.

## Contrast (WCAG AA)

- Normal text is at least 4.5:1 against its background. Large text is at least 3:1.
- UI boundaries and meaningful icons are at least 3:1 against adjacent colors.
- Check burgundy, warm off-white, charcoal, muted neutrals, and metallic accents. Check text that sits over imagery or the 3D scene.
- Focus indicators meet contrast against the surface behind them.
- Do not assume the palette passes. Record the pairs that were measured.

## Responsive

Review at these widths: **375, 768, 1280, and 1920**.

- No horizontal scrolling and no clipped or overlapping content.
- Hierarchy and whitespace still hold. Sections do not collapse into a stack of identical cards.
- Touch targets are usable at 375. Hover-only controls have a pointer-free equivalent.
- The static fallback (no 3D) is checked at the same four widths.

## Keyboard and focus

- Every interactive control is reachable in a logical tab order.
- Focus is visible on the Setuva surfaces, including burgundy.
- No keyboard trap. Dialogs, if any, move focus in and return it on close.
- Buttons and links have accessible names. The 3D canvas is not a keyboard dead end and is not the only way to understand the page.

## Motion

- Each 3D or animation effect has a stated purpose (guide attention, show a state change, or reinforce the bridge).
- `prefers-reduced-motion: reduce` removes or simplifies movement, including GSAP and Framer Motion.
- Scroll storytelling does not hijack native scrolling.
- Timelines, scroll triggers, and imperative animations are cleaned up on unmount.

## Lighthouse

Run Lighthouse on the public page and record Performance, Accessibility, Best Practices, and SEO, plus LCP, CLS, and INP.

- Accessibility findings that are contrast, name, or keyboard failures block the review even if the category score looks acceptable.
- Compare against the previous run when one exists, and explain any regression.
- Run once with 3D allowed and once with the non-WebGL or reduced-motion fallback, so the score is not hiding the canvas cost.

## Bundle check

- The 3D scene is loaded with `next/dynamic` and `ssr: false`. It is not in the initial JavaScript bundle.
- Confirm that in the production build output (the canvas chunk is separate and not imported by the first route bundle).
- Record the size of any dependency added for this work.
- No second animation library is doing the same job as GSAP or Framer Motion.

## Layout shift

- The canvas, images, and font loading reserve their space. Turning 3D on or off does not jump the page.
- CLS from the Lighthouse run is recorded. A shift caused by late fonts, late images, or the canvas mounting is a failure.
- Skeletons and fallbacks match the final layout closely enough that content does not reflow when they resolve.
