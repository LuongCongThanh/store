---
status: accepted
date: 2026-12-05
implementation: partial
supersedes: [0006]
superseded-by: []
---

# 3D is the main experience of the storefront

## Bối cảnh

ADR 0006 made the home page the one full-page 3D surface, and the PDP had a Trình xem 3D that loaded only after the buyer pressed "Xem 3D" and changed only fabric and colour. The shop owner decided on 2026-12-05 that the storefront sells made-to-measure Bộ vest through 3D first: on the PDP the buyer designs the suit on a Người mẫu 3D and sees the whole look before asking for a consultation, and the brand scene reaches beyond the home page. Ticket 73 showed the mechanics work (load, swap material, dispose, keyboard, reduced motion) with a sample model. This ADR records the new scope; ADR 0006 stays accepted for how the scene is built.

## Quyết định

- **Trình thiết kế 3D replaces Trình xem 3D on the PDP.** One 3D frame, one name. The buyer picks options in the DOM panel beside the gallery; the Người mẫu 3D wearing the Bộ vest changes with them and can be rotated and zoomed. Options reach the 3D model in steps: fabric and colour together with the Kiểu vest (cut) first (fabric is a texture loaded from fabric data; each Kiểu vest is its own model, in the middle Phom), lapel style second (swap the lapel mesh only, for cuts that have lapels), fit (Phom) third (one model per Kiểu vest × Phom). Until a step ships, its options show as images. The default look is a black suit in the classic cut. The asset brief asks the modeller for a model ready for all three steps: lapel, body and sleeves as separate, named meshes.
- **The PDP shows 3D without a button on capable desktops.** When `useCanRender3D` is `ready` on the `full` tier (desktop ≥ 1024 px with a fine pointer, WebGL2, no reduced motion, no save-data or 2G, enough memory and cores), the image loads first and stays the LCP element; the model loads by itself when the browser is idle and replaces the image without a visible jump. In every other case where WebGL2 works (phones and tablets, reduced motion, constrained network or hardware) the image stays and a "Xem 3D" button loads the model on demand; reduced motion still means no automatic rotation. Without WebGL2 there is only the image and no button. The gate moves out of `home/_lib` so the PDP can share it. (Chưa triển khai: xem Trạng thái triển khai.)
- **The scroll scene reaches content pages.** The abstract cloth scene of ADR 0006 may run behind editorial content pages (Phong cách and Quy trình pages once they exist) and behind the top of the product listing above the grid, under the same two-layer, gate and fallback rules. It never runs on the product grid, filters, cart, wishlist, checkout, auth, account or orders. (Chưa triển khai: xem Trạng thái triển khai.)
- **3D files have their own service-worker cache.** Model and texture files (`.glb`, `.ktx2`) leave the shared `others` runtime cache (network first, 32 entries, 24 h) and go to a dedicated cache-first cache with a small entry limit. File names carry a content version, so an updated model gets a new URL instead of a stale copy.

## Các phương án đã cân nhắc

- **Keep the click-to-load Trình xem 3D**: lightest on data and GPU, but 3D stays a side feature the buyer may never open, against the shop's positioning.
- **Load 3D by itself on phones too**: rejected for now. A compressed suit model is still about 2 MB, which costs the buyer's mobile data and battery on every PDP visit; revisit after measuring the real suit model on phones.
- **All options in 3D from the first release**: rejected. Every Kiểu vest × Phom × lapel style is its own build; the first step needs one model per Kiểu vest, and only the classic cut if the quote for all cuts is too high.
- **Exclude 3D files from the service worker**: simplest, and right while the viewer was click-to-load. With 3D shown on every capable PDP visit, a returning buyer gains from a cached model, so a dedicated, bounded cache is worth it.

## Hệ quả

- `DESIGN.md`, the 3D section of the architecture, the business doc [Trình thiết kế 3D](../business/product-3d-viewer.md) and `GLOSSARY.md` follow this ADR. ADR 0006's "No scene on any other route" is replaced by the content-page rule above.
- The suit model is now on the critical path of the PDP experience: ticket 74 (asset brief and compression measurement) comes before any production Trình thiết kế 3D work, and the size budget is set from that measurement.
- PDP performance checks change: LCP is still the image, and the automatic model load must not delay it or the buy path; the thresholds from ticket 73 apply until the real model is measured.

## Trạng thái triển khai

- Đã có: cache riêng cho `.glb` và `.ktx2` trong service worker (`src/pwa/asset-3d.ts`, `src/pwa/runtime-caching.ts`).
- Chưa có Trình thiết kế 3D trên PDP. PDP dùng `ProductViewer3D` với [mô hình vest minh họa](../business/product-3d-viewer.md#mô-hình-vest-minh-họa) dựng bằng code, làm khung mặc định trên mọi máy có WebGL2, chỉ cho sản phẩm thuộc danh mục Bộ vest (`bo-vest`; người dùng chốt 2026-12-25, thay quyết định trước đó cùng ngày là hiện trên mọi PDP); chưa có model thật, chưa đổi Kiểu vest. Gate `useCanRender3D` vẫn ở `home/_lib/hooks/`, PDP chưa dùng chung. Ticket theo dõi: [75](../../supporting/plan/tasks/todo/75-pdp-3d-designer-fabric/spec.md).
- Chưa có scene sau phần đầu trang danh sách. Ticket theo dõi: [77](../../supporting/plan/tasks/todo/77-listing-scroll-scene/spec.md).
- Chưa có trang nội dung Phong cách và Quy trình, nên cũng chưa có scene ở đó. Chưa có Ticket.
- Scene vải hiện chỉ chạy trên trang chủ. Không coi các mục chưa có là hành vi hiện tại.
