# MiAu

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md) · [Italiano](README.it.md) · [Français](README.fr.md)

> This translation was made by AI. The original text is the [Portuguese one](README.pt-BR.md). The
> translations inside the app were also made by AI.

A desktop pet, cat or dog, that types along with you. Windows, macOS and Linux (X11).

![The MiAu pets: cats, the caramel mutt, the five breeds and a sleeping cat](docs/images/pets.png)

> **This project is a replica of the concept of [Little One](https://xiaozhilittleone.com/).**
> Please visit and support the original project: the idea is theirs.
>
> MiAu was a test of using AI agents to develop an application. It has no connection with Little One
> or its creator, and it uses no code or art from the original.

## Downloads

To use MiAu, download the file for your computer and open it. There is nothing to compile.

| Your computer | Download |
|---|---|
| Windows 10 or newer | [MiAu for Windows](../../releases/latest/download/MiAu-windows.exe) |
| Mac with Apple chip (M1 or later) | [MiAu for Apple Mac](../../releases/latest/download/MiAu-mac-apple.dmg) |
| Mac with Intel processor | [MiAu for Intel Mac](../../releases/latest/download/MiAu-mac-intel.dmg) |
| Ubuntu, Debian, Mint | [MiAu .deb](../../releases/latest/download/MiAu-linux.deb) |
| Fedora, openSUSE | [MiAu .rpm](../../releases/latest/download/MiAu-linux.rpm) |
| Other Linux | [MiAu AppImage](../../releases/latest/download/MiAu-linux.AppImage) |

On a Mac, to find the chip: Apple menu → "About This Mac".

Your system warns that the author is unknown, because the installer has no paid certificate.

- **Windows:** on the "Windows protected your PC" screen, click "More info" and then "Run anyway".
- **Mac:** the system asks for two permissions. Follow [Permissions on Mac](#permissions-on-mac).
- **Linux:** needs Ubuntu 22.04, Debian 12 or newer, in an X11 session. On Wayland, the system does
  not give out the keys of other windows. For the AppImage, mark the file as executable first.

### Mods

The example mods come with the app, turned off. Right-click the pet, choose "Customize pet…" and
tick the mod under **Mods**.

To use someone else's mod, click **Install mod…** and choose the `.zip` file. Install only mods from
people you trust. For the breeds: turn on the **Breeds** mod, click **Dog** and choose under
**Breed**.

## Permissions on Mac

MiAu has no paid Apple certificate. So the Mac asks for your approval, once. The pictures below are
from a Mac in Portuguese.

**1. Open the app.** Open the `.dmg`, drag MiAu to Applications and open it. The Mac says the item
was not opened. Click **Done** or **OK**, not "Move to Trash".

**2. Allow the app.** Open the Apple menu → System Settings → Privacy & Security. Scroll down to
"Security" and click **Open Anyway**.

<img src="docs/images/mac-ajustes.png" width="560" alt="System Settings, Privacy & Security, with the Open Anyway button">

**3. Confirm.** Click **Open Anyway** again.

<img src="docs/images/mac-confirmar.png" width="220" alt="Open MiAu dialog, with the Open Anyway button">

**4. Allow the keys.** To type along, MiAu needs to know that a key was pressed. Click **Open System
Settings** and turn MiAu on under "Input Monitoring". Quit MiAu (from the paw icon) and open it again.

<img src="docs/images/mac-teclas.png" width="420" alt="Keystroke Receiving dialog, with the Open System Settings button">

See [Privacy](#privacy) for what the app does with the keys.

**After updating MiAu,** the Mac may ask for all of this again. If the pet does not type although the
permission is on, remove MiAu from the "Input Monitoring" list (− button) and open the app.

### The pet stopped typing on Mac

The Mac may stop giving the keyboard and mouse to MiAu, even with MiAu turned on under "Input
Monitoring". The pet falls asleep and does not wake up. After one minute of use, it warns you in a
balloon. To fix it:

1. Quit MiAu from the paw icon.
2. Open System Settings → Privacy & Security → Input Monitoring.
3. Select MiAu and click **−** to remove it. Turning it off and on is not enough.
4. Click **+** and choose MiAu in Applications.
5. Open MiAu again.

## Logs

If something fails, click the paw → **Open log folder** and send the file. The log stays on your
computer only and takes at most 1 MB. It records opening, closing, errors and the computer coming
back from a pause. It records no keys, no key counts and no mouse position.

## What the pet does

- Types when you type and uses its mouse when you use yours.
- Follows the pointer with its eyes and lies on the keyboard after 30 s without use.
- Is a cat or a dog, with colour and pattern for each part of the body.
- Wears a beanie, glasses, bow tie and sweater. Keyboard and mouse can be changed too.
- Takes mods in Rust, JavaScript and Python, or made of drawings only.
- Speaks English, Portuguese, Spanish, Italian and French. It follows the language of your system.
  To change it, use **Language** in the menu. With any other system language, it opens in English.

## Privacy

To type along, MiAu reads the keyboard and mouse of the whole computer. The name of a key is used
only to choose the paw. It is not kept, recorded or sent. The app does not use the network. A mod
receives neither the keys nor the pointer position, and has no access to the network or to files.

## Use

- Drag with the left button to move it.
- Hover over its head for a moment to pet it.
- Right-click it, or use the tray icon, to open the menu.
- In "Customize pet…", choose cat or dog and the colour and pattern of each part. "Custom" brings
  back your last painting.
- In the same window, drag **Size** from 50% to 200%. The menu has five shortcuts.
- In the same window, dress the pet, dye each piece and turn mods on.
- With "Click-through" on, use the tray icon to turn it off.

The options and position are kept in `settings.json`, in the configuration folder of the app:

| System | Folder |
|---|---|
| Linux | `~/.config/br.com.miau.app/` |
| Windows | `%APPDATA%\br.com.miau.app\` |
| macOS | `~/Library/Application Support/br.com.miau.app/` |

## Running from source

### What you need

On every system: [Git](https://git-scm.com), stable [Rust](https://rustup.rs) and
[Node.js](https://nodejs.org) (the build uses version 24).

- **Debian/Ubuntu:**

      sudo apt install build-essential libwebkit2gtk-4.1-dev libxdo-dev \
        libayatana-appindicator3-dev librsvg2-dev libxtst-dev libxi-dev

- **Windows:** [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/),
  with "Desktop development with C++". WebView2 already comes with Windows 10 (1803) and newer.
- **macOS:** `xcode-select --install`.

Other Linux distributions: see the
[Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).

### Run

    git clone https://github.com/YuriTimafejn/miau.git
    cd miau
    npm install
    npm run tauri dev

### Build the installers

    npm run tauri build

The example mods go inside the app. Those with logic must be compiled first, as
[docs/mods.en.md](docs/mods.en.md) explains. Otherwise the app builds without them and says so.

The built app and the installers are in `target/release/`, the installers under `bundle/`. Each
system builds only its own installers.

### Tests

    cargo test -p miau-core -p miau-host
    npm test

## Mods

A mod is a folder. It can bring items, dog breeds and logic. Every mod starts off. The examples below
come with the app. Yours go into the `mods/` folder, inside the configuration folder, with the
**Install mod…** button or by copying the folder. A mod of yours with the name of an example takes its
place.

| Example | What it does | Language |
|---|---|---|
| [`racas`](examples/mods/racas) | five dog breeds | drawings only |
| [`carinho`](examples/mods/carinho) | petting puts on a bow | Rust |
| [`curtindo-um-som`](examples/mods/curtindo-um-som) | headphones and dancing | Rust |
| [`contador`](examples/mods/contador) | celebrates every 100 keys | JavaScript |
| [`pausa`](examples/mods/pausa) | asks for a break | Python |

- [How to make mods](docs/mods.en.md): format, events, requests, limits and how to compile.
- [How to make items](docs/items.en.md): clothes, accessories, keyboard and mouse.

## Structure

- `core/`: behaviour of the pet, with no window or operating system.
- `src-tauri/`: window, keyboard and mouse reading.
- `src/`: screens. `src/art/cat.svg` is the art of the cat and the dog. The `feline` and `canine`
  groups are what differs between them. Whoever edits the art keeps the layer `id`s and the `wear`
  groups. The texts of each language are in `src/i18n/`.
- `items/`: the clothes, accessories, keyboard and mouse of the app.
- `host/`: runs the logic of the mods, isolated.
- `examples/mods/`: the example mods, which go inside the app.
- `scripts/`: gathers the example mods before building.

## License

[MIT](LICENSE). You can use, copy, change and distribute it, keeping the copyright notice.
