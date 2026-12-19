# Capability `design-assets`

The ticket comes with mockups (PNG exports, Figma frames). This capability keeps them as sources, takes exact values from them, and records every difference between the built screen and the mockup.

## When it applies

On when tickets carry mockup images or Figma links, and the user approves. Figma values come from the Figma MCP when the agent has it; otherwise from exported PNGs with `<dt> sample-px`.

## Config

```json
"design-assets": {
  "enabled": true,
  "iconDir": "node_modules/<icon set>/svg",
  "figma": "figma MCP"
}
```

- `iconDir` (optional): a folder of the project's icon library as SVG files, for `<dt> match-icon`.

## Steps it adds

- **Spec (phase 1):** save each mockup under `.delivery/<key>/sources/mockups/` with a name that says what it shows (`<AC>-<screen>-<state>.png`); the fingerprint check covers that folder. Spec section 2 links each on-screen AC to its mockup. Figma: store the node ids and, per AC, the values the code needs (colours, spacing, typography, icon names) as mockup notes, so no later phase reads the image again.
- **Code:** colours, spacing and typography from the design tokens the project already has; a mockup value with no token → spec question (new token or nearest existing). Read colours with `<dt> sample-px` instead of guessing from the image. An icon: `<dt> match-icon` against the project's icon library; no match → export the design icon as its own component.
- **Verify / review:** compare the built screen with each mockup (capability `visual` baselines when on, otherwise one screenshot per AC state). Every difference in layout, labels, colour or typography is a row of `docs/tickets/<KEY>/<KEY>-ui-gap.md` (`templates/gap.md`): fixed, or a question with its answer. A screen with no mockup gets one "not compared" row, for G2.

## Commands

- `<dt> sample-px <png> <x,y,w,h> [...] [--ink #rrggbb]`: per region, the darkest (ink) and lightest (background) colour, and with `--ink` the opacity the region implies for that colour. PNG: non-interlaced, 8 / 16 bit.
- `<dt> match-icon <design.svg> [--dir <folder>] [--top 5]`: ranks the folder's SVG icons by shared moveto points, normalised to each viewBox.
