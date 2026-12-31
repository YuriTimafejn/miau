# How to make clothes, accessories, keyboards and mice

English · [Português](items.md)

> This translation was made by AI. The original text is the [Portuguese one](items.md).

An item is a folder. The folder name is its identifier: lowercase letters, numbers and hyphens.

```
my-hat/
  item.json      name, place on the body and colours the person can change
  awake.svg      drawing for the awake pet
  sleeping.svg   drawing for the sleeping pet (optional)
```

Copy the folder into the `items` folder of MiAu and reopen the customization window. The window shows
the path of that folder and the reason when an item is rejected.

The items of the app, in [`items/`](../items), use this format. Start from one of them.

## item.json

```json
{
  "name": "Beanie",
  "slot": "head",
  "colors": [{ "key": "main", "label": "Beanie", "default": "#d94f4f" }]
}
```

- `slot`: `head`, `face`, `neck`, `body`, `keyboard` or `mouse`. The pet wears one item in each place.
- `name` and `label` can have [one version per language](mods.en.md#texts-in-several-languages).
- `keyboard` and `mouse` replace the default drawing. They use only `awake.svg`, because they look the
  same while the pet sleeps. To light something on a key or a click, give a shape
  `class="light-left"` or `class="light-right"`. The lights of the default drawing go with it.
- The default keyboard sits at `x=22 y=156`, 154 × 36. The default mouse at `x=194 y=158`, 27 × 36.
- `colors`: optional. The drawing reads each colour as `var(--dye-key)`, for example
  `style="fill: var(--dye-main)"`.
- An identifier already in use is refused, so a folder cannot replace an item of the app.

## Drawings

Draw on the same canvas as the pet: `viewBox="0 0 240 200"`. Use
[`src/art/cat.svg`](../src/art/cat.svg) as a guide under your layer. Without `sleeping.svg`, the item
is not seen while the pet sleeps.

The app accepts shapes only:

- Elements: `g`, `path`, `circle`, `ellipse`, `rect`, `line`, `polyline`, `polygon`.
- Attributes: geometry, `transform`, `fill`, `stroke` and variations, `opacity`, `style`.
- `class="outline"` gives the same outline as the pet. `light-left` and `light-right` are the lights.

Script, style, image, text, gradient or link refuse the whole item. Convert text to paths. Inside
`style`, only painting properties count (`fill`, `stroke`, `opacity`). Editor metadata, `id` and
unknown attributes are removed. Each file is up to 64 KB.
