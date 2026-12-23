---
status: ready-for-agent
blocked-by: []
pr:
kind: ui
approved:
  files: []
  commands: []
retro-turns:
allow-test-changes: false
---

# Spec 77: Scene vải phía sau phần đầu trang danh sách

Branch: `feature/77-listing-scroll-scene`

Part of: [Kế hoạch 3D atelier](../../../initiatives/atelier-home-3d/map.md).

## Problem Statement

[ADR 0008](../../../../../canonical/adr/0008-3d-is-the-main-storefront-experience.md) mở scene vải của [ADR 0006](../../../../../canonical/adr/0006-home-scroll-driven-3d-page.md) ra ngoài trang chủ: phần đầu trang danh sách (trên lưới sản phẩm) và các trang nội dung Phong cách, Quy trình khi có trang riêng. Scene hiện nằm trong `home/_lib` và chỉ biết các phần của trang chủ. Ticket này chỉ làm trang danh sách; trang Phong cách và Quy trình đưa scene vào trong ticket riêng của từng trang.

## Solution

Hướng đã chốt:

- Tách scene vải (gate, canvas, vật liệu) thành phần dùng chung theo ADR 0004; mỗi trang tự khai báo keyframe camera và mốc dừng.
- Trang danh sách: scene chỉ sau phần đầu trang, dừng vẽ trước lưới sản phẩm; lưới, bộ lọc và phân trang giữ DOM.
- Chuyển động theo cuộn dùng GSAP ScrollTrigger + Lenis theo [ADR 0009](../../../../../canonical/adr/0009-scroll-motion-gsap-and-lenis.md). Lenis cuộn cả cửa sổ của trang danh sách, nên bộ lọc, phân trang, anchor và bàn phím phải chạy như khi cuộn gốc. Nếu trang chủ chưa chuyển sang GSAP khi làm ticket này, giữ trang chủ như cũ; không chuyển trang chủ trong ticket này.
- Cùng luật hai lớp, gate và fallback DOM của ADR 0006.

## Acceptance criteria

- [ ] Desktop tier `full`: scene vải chạy sau phần đầu trang danh sách và dừng vẽ (không chỉ ẩn) trước lưới sản phẩm.
- [ ] Mobile, reduced motion, không WebGL2: trang danh sách là DOM, không tải chunk 3D.
- [ ] Lưới, bộ lọc, sắp xếp và phân trang giữ DOM; focus, bàn phím, anchor và URL filter chạy như khi cuộn gốc, kể cả khi Lenis bật.
- [ ] Tween, ScrollTrigger và Lenis được gỡ khi rời trang (test unmount).
- [ ] Trang chủ vẫn chạy như trước: test journey và gate hiện có xanh.
- [ ] LCP và FPS không tệ hơn ngưỡng trong metric ticket 69; ghi số trong `metric.md`.

## Comments

- 2026-12-23: Người dùng chuyển sang `ready-for-agent`: 69 đã `done`, trang chủ đã dùng GSAP và Lenis. Làm song song với 86, 85, 57 trong worktree riêng.
