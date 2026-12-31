# How to make mods

English · [Português](mods.md)

> This translation was made by AI. The original text is the [Portuguese one](mods.md).

A mod is a folder. The folder name is its identifier: lowercase letters, numbers and hyphens.

```
my-mod/
  mod.json      name, author and description
  plugin.wasm   the logic (optional)
  items/        items of the mod (optional), in the format of items.en.md
  breeds/       dog breeds (optional)
```

Copy the folder into the `mods` folder of MiAu (inside the
[configuration folder](../README.md#use)) and reopen the "Customize pet…" window. Every mod starts
off.

If your mod has the same name as a mod that comes with the app, yours is used. If its `api` is lower
than the one of the app's mod, the app's mod is used: an old copy does not hide the new version.

## Sharing a mod

Compress the mod folder into a `.zip`. The person clicks **Install mod…** and chooses the file. One
`.zip` can carry several mods, one per folder. Installing again replaces the previous version and
turns the mod off until the person turns it on. The limit is 128 MB unpacked and 2000 files.

A mod with only `items/` is enough to change keyboard, mouse or clothes. The folder name identifies
the mod: if you change it, the person loses the activation and the chosen colours.

```json
{ "api": 1, "name": "Petting bow", "author": "MiAu", "description": "What the mod does." }
```

`api` is the version of events and requests that the mod uses. The newest is `4`, which added texts
by language. `3` added breeds and `2` added `dance` and `stop_dancing`. Use `1` if the mod needs none
of this. An older MiAu refuses a mod of a higher version.

## Texts in several languages

A text can be plain or have one version per language:

```json
{ "api": 4, "name": { "en": "Party", "pt": "Festa" }, "description": "The same in every language." }
```

- The languages are `pt`, `en`, `es`, `it` and `fr`. If the person's language is missing, English is
  shown.
- It works for `name` and `description` of the mod, `name` and `label` of items, `name` of breeds and
  coats, and the `text` of the `say` request.
- The mod does not know which language the person uses. It sends all of them, and the app chooses.
- A mod with texts by language declares `"api": 4`.

## Dog breeds

Each folder inside `breeds/` is a breed. Its name follows the same rule as the mod name.

```
breeds/shiba/
  breed.json          name and usual coats
  front.svg           ears and muzzle (required)
  sleeping-front.svg  the same, with the dog asleep (required)
  behind.svg          behind the head, such as a mane
  markings.svg        patches on the face, under the eyes
  tail.svg            tail
  sleeping-behind.svg
  sleeping-markings.svg
```

```json
{ "name": "Shiba", "coats": [{ "name": "Red", "ears": "#d9863f", "body": "#d9863f",
  "tail_tip": "#f7e6cc", "paws": "#f7e6cc", "chest": "#f7e6cc", "eyes": "#3b261c" }] }
```

- 1 to 8 coats. The first is the one the dog gets when the person chooses the breed.
- The drawing uses the same 240x200 `viewBox` as items. The head is an ellipse with centre 120,76 and
  radii 64x50. Asleep, the centre is 77,134 and the radii 46x34. The app draws the body, head, eyes
  and paws, so items fit every breed.
- To follow the chosen coat, use `var(--ears)`, `var(--body)`, `var(--tail)`, `var(--paws)`,
  `var(--belly)` (chest and muzzle), `var(--line)` and `var(--pink)`. The class `outline` draws the
  outline, `muzzle` the muzzle and `muzzle-line` the mouth.
- The striped and patched patterns of ears and tail do not apply to breeds.
- A mod with breeds declares `"api": 3` or higher.

The example is [`examples/mods/racas`](../examples/mods/racas), with five breeds. It needs no
compiling: copy the folder to `mods/racas/`.

## Logic

`plugin.wasm` is an [Extism](https://extism.org) plugin. It exports the function `on_event`. The
function receives an event as JSON and returns a list of requests as JSON, or nothing.

### Events

| JSON | When |
|---|---|
| `{"kind":"start"}` | the mod was turned on, or the app opened with it on |
| `{"kind":"tap","hand":"left"}` | a key. The mod only knows which paw tapped |
| `{"kind":"click","button":"right"}` | a click |
| `{"kind":"petted"}` | petting |
| `{"kind":"sleep"}` and `{"kind":"wake"}` | the pet fell asleep or woke up |
| `{"kind":"minute","hour":14,"minute":5}` | once a minute, with the local time |

**Ignore the events and fields you do not know.** New versions of MiAu may add others. What a mod
makes the pet do is not told to any mod.

A mod never receives which keys were typed, or the pointer position.

### Requests

| JSON | What the pet does |
|---|---|
| `{"kind":"say","text":"Hi"}` | balloon of up to 80 characters. `text` can have [one version per language](#texts-in-several-languages) |
| `{"kind":"hearts"}` | shows hearts |
| `{"kind":"wear","item":"laco"}` | puts on an item of the mod's `items` folder |
| `{"kind":"take_off","item":"laco"}` | takes the item off |
| `{"kind":"sleep"}` and `{"kind":"wake"}` | sleeps or wakes |
| `{"kind":"dance"}` and `{"kind":"stop_dancing"}` | bobs its head, with little notes around (`api` 2) |

An item put on by a mod covers the person's choice without erasing it. It comes off when the mod is
turned off or the app closes. If two mods dress the same place, the newest one is seen. When it
leaves, the previous one returns.

### Limits

- No network and no files.
- 250 ms and 64 MB per event.
- Up to 8 requests per reply, 4 KB in total.
- If the mod fails or passes a limit, the app turns it off and shows why.

## Rust example

[`examples/mods/carinho`](../examples/mods/carinho): petting puts on a bow, which comes off after one
to two minutes. The mod also includes a pink keyboard. It does not change by itself: choose it under
"Keyboard".

```sh
rustup target add wasm32-unknown-unknown
cd examples/mods/carinho
cargo build --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/carinho.wasm plugin.wasm
```

`npm run tauri dev` and `build` take the compiled example into the app. To test on an installed MiAu,
compress `mod.json`, `plugin.wasm` and `items/` into a `.zip` and use **Install mod…**.

## Enjoying music

[`examples/mods/curtindo-um-som`](../examples/mods/curtindo-um-som) (Rust): the pet puts on
headphones and bobs its head while the mod is on. MiAu does not listen to the computer. The colour of
the cups and of the band are changed under "Clothes and accessories", on the "Head" line. The
headphones take the head slot and cover the beanie. Asleep, the pet keeps them on and stops dancing.
Compile it like the Rust example, changing the folder name. The output file is
`curtindo_um_som.wasm`.

## JavaScript and Python examples

- [`examples/mods/contador`](../examples/mods/contador) (JavaScript): every 100 keys, the pet
  celebrates.
- [`examples/mods/pausa`](../examples/mods/pausa) (Python): after 50 minutes with the pet awake, it
  asks for a break.

To compile both:

```sh
examples/mods/build-scripts.sh
```

The script works only on Linux x86_64 with glibc 2.39 or newer (Ubuntu 24.04, Debian 13). It downloads
the Extism compilers ([js-pdk](https://github.com/extism/js-pdk) and
[python-pdk](https://github.com/extism/python-pdk)) and
[Binaryen](https://github.com/WebAssembly/binaryen) into the `.tools/` folder of the project. It
installs nothing in the system.

**Careful before sharing a mod:** the Python compiler copies the environment variables of whoever
compiles into `plugin.wasm`, passwords and tokens included. The script above compiles with an empty
environment. If you call the compiler directly, use `env -i`. In Rust, the file keeps the path of your
home folder. To avoid it, compile with `RUSTFLAGS="--remap-path-prefix=$HOME=/build"`.

A ready `plugin.wasm` works on Linux, Windows and macOS, and goes into the app at the next `build`.

The JavaScript compiler also runs on Windows and macOS. The Python one has no Windows version and is
at version 0.1. A Python mod takes about 10 MB, a JavaScript one 2.4 MB and a Rust one 120 KB.
