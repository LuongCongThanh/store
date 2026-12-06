---
status: accepted
date: 2026-12-04
implementation: done
supersedes: []
superseded-by: [0007, 0008, 0009]
---

# The home page is a scroll-driven 3D page on desktop, over a complete DOM page

## Bối cảnh

`DESIGN.md` limits 3D to the Hero and the PDP, and the architecture treats WebGL as a small enhancement inside one component. For the atelier storefront (made-to-measure Bộ vest first, Hàng có sẵn second) we want the whole home page to feel like one 3D space as the buyer scrolls, not one 3D box in the Hero. This ADR allows that for `/[locale]/home` only, under the rules below.

## Quyết định

- **Two layers.** One WebGL canvas sits behind the page (`position: fixed`). Every heading, text, link, button and form stays in DOM sections that scroll normally above it. The scene only paints pixels; it never holds content, a link, a commerce action, focus or ARIA. Native page scroll drives the scene: scroll progress is read with Framer Motion `useScroll` and passed to the scene. We do not use drei `ScrollControls` (it creates its own scroll container and breaks keyboard scrolling, anchors and find-in-page), and we add no GSAP. (Replaced by [ADR 0009](0009-scroll-motion-gsap-and-lenis.md): GSAP ScrollTrigger reads the scroll and Lenis smooths it on scene pages; `ScrollControls` stays out.) The scene layer sits under the DOM content in an explicit stacking context (`z-index: -1` inside `main`), and the canvas itself sets `pointer-events: none`: the R3F wrapper takes pointer events by default, and the spike showed the canvas then swallows clicks on the opening buttons while the keyboard still works.
- **The DOM page is the fallback.** The same sections with a still image per section are what every buyer gets when the scene does not run. That page is built and shipped first; the scene is added behind it.
- **Gate.** The scene loads only from `useCanRender3D` (idle slot, WebGL2 probe, reduced motion, metered network, weak hardware) and only on the `full` tier: desktop width (≥ 1024 px) with a fine pointer. The gate keeps watching that media query, so a window narrowed below 1024 px drops back to the DOM page. Phones and tablets get the DOM page. Context loss falls back to the DOM page for the rest of the visit. The LCP element is DOM (text or the first section's image); the canvas takes over from that image with the existing handover pattern. (Replaced by [ADR 0007](0007-home-opening-image-stays-in-front.md): the opening image stays in front of the cloth.)
- **Interaction.** Scroll moves the camera and changes the scene; a light pointer parallax is allowed. There is no drag-to-rotate on home: dragging competes with scrolling and text selection, and inspecting a product belongs to the PDP.
- **Scope.** The scene stops drawing (not only hides) from the first section with an opaque background after the scene sections, and never later than the product grid. No scene on any other route; grid, filter, cart, auth and checkout stay as `DESIGN.md` says. (Widened by [ADR 0008](0008-3d-is-the-main-storefront-experience.md): the scene may also run behind content pages and the top of the product listing, never on the grid, filters, cart, wishlist, checkout, auth, account or orders.)
- **Content honesty.** Until the shop provides calibrated photos of real fabric, the scene shows abstract brand cloth with no fabric names and no product links, so it never implies a fabric the buyer can order.

## Các phương án đã cân nhắc

- **3D only in the Hero** (current rule): cheapest and already gated, but it does not give the whole-page experience we want.
- **Content inside the canvas** (a full WebGL site): loses SEO, keyboard and screen-reader access, and the buy path whenever WebGL fails. Rejected.
- **Pre-rendered video scrubbed by scroll**: light on the GPU, but cannot react to fabric changes later or show the 3D model of phase 2. Rejected for now.

## Hệ quả

- `DESIGN.md` ("3D hiện ở Hero và PDP") and the 3D section of the architecture must name the home page as the one full-page 3D surface once this ADR is accepted. (Thay bởi [ADR 0008](0008-3d-is-the-main-storefront-experience.md): scene còn được chạy sau trang nội dung và phần đầu trang danh sách, nên trang chủ không còn là bề mặt 3D toàn trang duy nhất.)
- A one-day spike (ticket `68-home-scroll-scene-spike`) measured LCP, scroll smoothness and memory on a production build in desktop Chrome: no LCP regression (median 292 ms off, 304 ms on, Lighthouse desktop network), no dropped frames at 75 Hz, about 5 MB more JS heap with no growth over five scroll cycles, and about 252 KB gzip of extra chunks loaded after LCP. It recommends accepting this ADR as written with the stacking, stop and resize rules above, and the thresholds for ticket 69 in its report. It was measured on one machine with a discrete GPU only; an integrated-GPU run is still owed.
- The current Hero carousel and its dissolve shader (`HeroSlides3D`, `dissolveShader`) are removed; `useCanRender3D` and the handover pattern are kept.
- When a 3D model of a Người mẫu 3D wearing a Bộ vest exists, it replaces the cloth in the first section and shares its asset and viewer code with the PDP (the viewer is now the Trình thiết kế 3D of [ADR 0008](0008-3d-is-the-main-storefront-experience.md)).
