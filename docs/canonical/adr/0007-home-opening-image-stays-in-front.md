---
status: accepted
date: 2026-12-05
implementation: done
supersedes: [0006]
superseded-by: []
---

# The opening image stays in front of the home scene

## Bối cảnh

ADR 0006 said the home scene canvas "takes over from" the opening image once its first frame is painted. Ticket 69 built it that way: the opening image faded out and the cloth showed in its place. On the real page the opening photo is the strongest picture of the made-to-measure Bộ vest, and the abstract cloth (ADR 0006, content honesty) cannot replace it. Ticket 72 changed this by the shop owner's decision; this ADR records it so ADR 0006 and the architecture agree.

## Quyết định

- The opening image is always visible, with or without the scene. The canvas sits behind the page as before, and the cloth shows around the image, not instead of it.
- The handover pattern of ADR 0006 is kept for everything else: the page is the DOM page until the scene's first frame, then `data-home-scene="on"` makes the scene sections see-through.
- The scene layer starts below the sticky header (`--header-height` in `src/styles/theme.css`), and the cloth fades in below the layer's top edge, so no cloth paints behind the header and the cut is not a hard line.

## Các phương án đã cân nhắc

- **Keep the ADR 0006 handover** (the canvas replaces the image): rejected, the opening loses its photo for abstract cloth.
- **Show the cloth over the image with transparency**: rejected, it makes the photo look washed out.

## Hệ quả

- ADR 0006 stays accepted; only its handover sentence for the opening image is replaced by this ADR.
- When the 3D Người mẫu wearing a Bộ vest replaces the cloth (ADR 0006, last consequence), this decision is revisited: a 3D model may take the image's place where the cloth could not.
