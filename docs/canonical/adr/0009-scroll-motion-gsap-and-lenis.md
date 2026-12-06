---
status: accepted
date: 2026-12-05
implementation: done
supersedes: [0006]
superseded-by: []
---

# Scroll motion on scene pages uses GSAP ScrollTrigger and Lenis

## Bối cảnh

ADR 0006 drove the home scene from native page scroll read by Framer Motion `useScroll`, and added no GSAP. The shop owner wants a richer home page (decided 2026-12-05): a pinned tailoring process that walks through five steps, an opening that shrinks as the buyer scrolls, a cloth that changes with each step, and smooth scrolling. After comparing GSAP with Framer Motion and Lenis with native scroll, the owner chose GSAP and Lenis. This ADR replaces only ADR 0006's "Framer Motion `useScroll`, no GSAP" sentence; every other rule of ADR 0006 stays.

## Quyết định

- **Where.** Lenis and GSAP ScrollTrigger run only on pages with the cloth scene: the home page, and the content pages and listing header allowed by [ADR 0008](0008-3d-is-the-main-storefront-experience.md). The PDP, product grid, cart, wishlist, checkout, auth, account and orders keep plain browser scroll.
- **Lenis scrolls the window**, not its own container, so anchors, keyboard scrolling and find-in-page keep working. Touch scrolling is not smoothed (Lenis' default). Lenis is off when the buyer prefers reduced motion.
- **One clock.** ScrollTrigger updates from Lenis' scroll event, and Lenis is driven by the GSAP ticker, so the scene, pinned sections and smooth scroll move on the same frame.
- **Split of work.** GSAP owns every scroll-linked motion on scene pages: pinning, scrubbed section effects, and the scene's camera and cloth keyframes (the journey stays pure and testable; GSAP only feeds it progress). Framer Motion keeps the UI motion it already owns: `Reveal`, hover and press feedback, dialogs, toasts. No component animates the same property with both.
- **React.** GSAP runs through `useGSAP` with a scope ref so every tween and ScrollTrigger is reverted on unmount and on route change. `gsap.matchMedia` drops scroll effects under reduced motion and below the scene breakpoint.
- **Unchanged from ADR 0006.** No drei `ScrollControls`, no content inside the canvas, the DOM page is the fallback, and phones and weak devices get the DOM page without the scene.

## Các phương án đã cân nhắc

- **Keep Framer Motion `useScroll` and native scroll** (ADR 0006): no new dependency and already wired, enough for the effects listed above. Not chosen: the owner preferred GSAP's timeline and pinning tools for the richer page, and smooth scrolling for its feel.
- **GSAP without Lenis**: keeps native scroll feel. Not chosen by the owner.
- **Lenis on every page**: one scroll feel site-wide, but smooth scrolling fights forms, on-screen keyboards and long checkout flows. Rejected.

## Hệ quả

- New dependencies: `gsap`, `@gsap/react`, `lenis`. GSAP is free under its standard licence, which only excludes tools that compete with Webflow.
- Implemented on 2026-12-06 (PR #238). Decision B31 in the [home 3D plan](../../supporting/plan/initiatives/atelier-home-3d/map.md#trang-chủ-mới-b25b37) planned a prototype on its own branch that is not merged, with tickets written after it; after reviewing the prototype the owner chose to merge it instead.
- `HomeScene` stops reading Framer Motion `useScroll`; scroll progress comes from ScrollTrigger. Tests of the pure journey stay; tests of the gate and fallback stay. The per-step rules of the pinned process are a pure module too (`processJourney.ts`).
- DOM controls tell the scene what to show (picked swatch, process progress) through one mutable `sceneSignals` object that the scene reads in its frame loop, not React or Zustand state: the scene samples it every frame, so a store subscription would only add re-renders. Writers reset their fields on unmount, and tests reset it after each test.
- Performance checks of ADR 0006 still apply (LCP is DOM, no dropped frames on the reference machine). They have not yet been measured again with Lenis and GSAP loaded; that measurement is still open.
- Lenis' smooth scroll on desktop changes how the page feels on trackpads; if buyers report lag, turning Lenis off does not affect GSAP effects.
