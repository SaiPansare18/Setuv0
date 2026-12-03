---
name: 3d-web-design
description: Setuva visual identity, design system, 3D scenes and animation using Three.js, React Three Fiber, Drei, GSAP and Motion. Use when designing or styling UI, setting colors, typography or spacing, building hero or landing sections, creating 3D objects or scenes, adding transitions, scroll effects or micro-interactions, or optimizing 3D and animation performance.
---

# 3D and Visual Design

Owns the Setuva look and feel. Component and data-layer rules live in `frontend-engineering`. Brand direction in prose is `docs/DESIGN_BRIEF.md`. Borrowed UI is gated by `docs/COMPONENT_SOURCING.md`. The review pass is `docs/DESIGN_REVIEW_CHECKLIST.md`.

## Brand direction

Setuva must feel like a premium, distinctive technology product, not a generic AI-generated SaaS site.

- **Core metaphor:** a bridge connecting two sides, organizers and sponsors. Major visual decisions should support it, or at least not contradict it.
- **Signature concept:** one distinctive 3D bridge connecting organizers and sponsors, with cinematic lighting and material depth. This is the brand object. It is not a gallery of unrelated 3D props.
- **Palette:** deep burgundy and wine, warm off-white, charcoal, muted neutrals, restrained metallic accents.
- **Visual language:** layered 3D objects, depth, shadow and lighting, architectural and geometric forms.
- **Typography:** a sophisticated, deliberate pairing (display plus text face) with a clear scale and hierarchy. Keep to few fonts, loaded via `next/font`. Candidate pairings, with licences, are proposed in `docs/DESIGN_BRIEF.md`. Do not install a face until one pairing is explicitly approved.
- **Space:** intentional whitespace, composed layouts, strong hierarchy. Vary section structure; avoid a stack of identical card grids.

## Avoid

Generic layouts, repeated gradient backgrounds, excessive glassmorphism, random floating objects, animation with no purpose, overloaded screens, and unmodified library components. Usability and performance always outrank spectacle.

## Design tokens (single source of truth)

- Define color, typography, spacing, radius, shadow, motion duration and easing as tokens in the Tailwind configuration and CSS variables. Components reference tokens only.
- Define semantic tokens (surface, text, accent, border, success, warning, danger) on top of raw palette values so the system evolves in one place.
- Verify contrast for every text/background pair, including text over 3D or imagery.
- Never hardcode hex values, font sizes or durations inside components.

## Where 3D belongs

Use 3D selectively. The signature bridge may appear in the hero and in **at most one more section**. Nowhere else.

Do not use 3D for routine screens (dashboards, forms, tables, settings) or as decoration between sections. Every 3D or animation effect needs a stated purpose: what it communicates, written next to the work, and whether its cost is justified. If a static image, CSS or SVG achieves the same effect, use that. The page must be complete and understandable with no 3D at all.

## 3D implementation rules

- Use React Three Fiber with Drei helpers. Reach for raw Three.js only when needed.
- 3D code is client-only. Load the canvas with `next/dynamic` and `{ ssr: false }`. It is never in the initial bundle, and it never blocks first paint or primary content.
- Keep scenes small: few meshes, instancing for repeated objects, simple materials, limited lighting, restrained shadows and post-processing. Lighting and materials should read as cinematic and physical, not as a flat demo shader.
- Compress assets (optimized glTF with Draco or Meshopt, compressed textures). Set explicit asset budgets and report them.
- **Performance budget:** 60 fps on desktop and 30 fps or better on mobile, on a mid-range device profile, not only a development machine. If the scene misses the budget, simplify it or remove it.
- Cap `devicePixelRatio` and record the cap. Render on demand when the scene is static. Pause rendering when the canvas is off-screen or the tab is hidden.
- No per-frame allocations. Do not create objects, vectors, materials, or closures inside the render loop.
- Dispose of geometries, materials, textures, and the renderer on unmount. No leaks across route changes.
- Wrap the canvas in an error boundary. A render or WebGL failure shows the static fallback and leaves the rest of the page usable.

## Mandatory fallbacks

The page works without 3D. Ship all of these:

- `prefers-reduced-motion: reduce` — no canvas motion; static presentation.
- No WebGL — static image or composed layout that still communicates the bridge.
- Low-power devices — 3D disabled or replaced by the static fallback.
- Mobile — the same fallback when the frame budget cannot be met. Do not ship a degraded scene that drops below 30 fps.
- Error boundary — canvas failure cannot blank the page.

Give the canvas an accessible text equivalent for essential content; mark it decorative otherwise.

## Animation rules

- **GSAP** for scroll storytelling and timeline sequences. **Framer Motion** (the Motion library) for UI micro-interactions and small state transitions. Never use both for the same effect, and do not add a third animation library.
- Every animation needs a stated purpose: guide attention, show a state change, or reinforce the bridge story. Remove it otherwise.
- Use one motion language: shared duration and easing tokens, no ad hoc values.
- Animate transform and opacity; avoid animating layout properties.
- Honor `prefers-reduced-motion` by removing or simplifying movement.
- Clean up on unmount. Revert GSAP contexts and kill ScrollTriggers. Return a cleanup function for imperative Framer Motion animations. Avoid scroll-jacking that fights native scrolling.
- Micro-interactions (hover, press, focus, success) are consistent and subtle.

## Using component libraries

References: 21st.dev, Magic UI, Aceternity UI, React Bits, Uiverse, Kokonut UI, shadcn/ui, v0. Before use, complete `docs/COMPONENT_SOURCING.md`: licence, dependencies, accessibility, responsiveness, performance, adaptation to Setuva tokens, and a registry entry. Never ship a visibly off-the-shelf component.

## Performance and quality gates

- Measure bundle size impact, frame rate against the budget above, and LCP/CLS on pages with 3D. Run the pass in `docs/DESIGN_REVIEW_CHECKLIST.md`.
- If a scene cannot hold 60 fps on desktop or 30 fps on mobile, simplify it or remove it.
- Check layouts at mobile, tablet and desktop, in the final palette, with every mandatory fallback active.

## Definition of done (design/3D)

Tokens used throughout, contrast verified, every mandatory fallback and the error boundary handled, the canvas absent from the initial bundle, assets within budget, frame rate within budget, no per-frame allocations, no console warnings or memory leaks, cleanup on unmount, visuals consistent with the signature bridge, and a short note stating the purpose and cost of each 3D or motion element.
