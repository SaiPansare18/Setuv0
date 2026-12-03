# Component sourcing

Checklist for any UI taken from outside the repository. A component is not approved because it looks finished in a gallery. It is approved when the checks below are recorded and the result looks like Setuva.

Allowed reference sources:

- [21st.dev](https://21st.dev)
- [Magic UI](https://magicui.design)
- [Aceternity UI](https://ui.aceternity.com)
- [React Bits](https://reactbits.dev)
- [Uiverse](https://uiverse.io)
- [Kokonut UI](https://kokonutui.com)
- [shadcn/ui](https://ui.shadcn.com)
- [v0](https://v0.dev)

shadcn/ui and Radix are the preferred base for interactive primitives. The other sources are references for ideas and motion, not a kit to assemble. Do not combine unrelated snippets into one page.

## Checklist

Complete every item before the component is used. If any item fails, do not ship it.

### Licence

- Record the licence named on the source page at the time of copying, plus the URL and date.
- Confirm commercial use and modification are allowed, and whether attribution is required.
- Reject unclear, non-commercial, "demo only", or incompatible terms. Do not assume a gallery snippet is MIT because a neighbouring project is.
- Note extra terms (reserved names, no-resale, attribution in the UI).

### Dependencies

- List every package the snippet imports.
- Prefer dependencies the stack already uses (React, Next.js, Tailwind, Radix, shadcn/ui, Framer Motion, GSAP).
- Reject a snippet whose only value is a new library. Confirm any new package is maintained and licensed for this project before adding it. This checklist does not authorize an install.
- Note client-only requirements (`"use client"`, WebGL, observers).

### Accessibility

- Keyboard operable, with a visible focus style that survives the Setuva restyle.
- Name, role, and label are correct. Decorative motion and canvases are hidden from assistive tech, with a text equivalent where the content matters.
- Contrast meets WCAG AA on Setuva surfaces, not on the source's original background.
- `prefers-reduced-motion` is respected. The control still works with motion off.
- No information is conveyed by color or motion alone.

### Responsiveness

- Check at 375, 768, 1280, and 1920 px.
- No horizontal scrolling, clipped text, or hover-only actions.
- Touch targets stay usable. Layouts that only work on the gallery's desktop frame are rewritten.

### Performance

- Estimate the cost: extra JavaScript, continuous animation, scroll listeners, canvas, or large assets.
- Animation uses transform and opacity, and is cleaned up on unmount.
- Anything 3D also has to meet the budget in the `3d-web-design` skill (lazy-loaded, not in the initial bundle, fallbacks, frame rate).
- Reject effects that exist only as a demo (infinite particle fields, mouse-trail canvases, decorative blur stacks).

### Adapt to Setuva tokens

- Replace source colors, radii, shadows, fonts, and easings with Setuva tokens. No hardcoded gallery hex values left in the component.
- Remove generic SaaS styling: default gradients, glass panels, floating orbs, and unedited showcase copy.
- Rewrite copy so it follows the public copy rule (organizer-initiated flow only; no invented claims).
- Match existing Setuva components before adding a near-duplicate.

## Registry

Record every borrowed component here, including ones that were heavily rewritten. If nothing has been copied, leave the table empty.

No components have been borrowed yet.

| Component | Source | URL | Licence | Date | What changed | Notes |
|---|---|---|---|---|---|---|
| | | | | | | |
