# Review: Standards

Không có lỗi high hay medium.

1. low, `Header.tsx` `CountBadge`: props khai báo inline (`typescript-strict-style.md`: "Name props `<Component>Props`").
2. low, `CountBadge`: các mốc 0, 1–99 và trên 99 không có test component (`testing.md`: "lowest layer sufficient").
3. smell, `Header.tsx`: `search.isOpen && 'max-lg:…'` lặp ở ba phần tử.
4. low, `e2e/home.spec.ts`: phép đo cuộn ngang, tìm cặp chồng nhau và `MIN_TARGET_PX` trùng với nhóm test Footer.
5. smell, `e2e/home.spec.ts`: tên `boxes` dùng cho hai loại danh sách.
6. low, `report.md`: `lint:tooling` và `format:check` không có dòng trong gate; cần đối chiếu.
