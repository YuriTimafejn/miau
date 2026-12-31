# MiAu

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md) · [Italiano](README.it.md) · [Français](README.fr.md)

> Esta traducción fue hecha por IA. El texto original es el [portugués](README.pt-BR.md). Las
> traducciones dentro de la aplicación también fueron hechas por IA.

Una mascota de escritorio, gato o perro, que escribe contigo. Windows, macOS y Linux (X11).

![Las mascotas de MiAu: gatos, el mestizo caramelo, las cinco razas y un gato dormido](docs/images/pets.png)

> **Este proyecto es una réplica del concepto de [Little One](https://xiaozhilittleone.com/).**
> Visita y apoya el proyecto original: la idea es suya.
>
> MiAu fue una prueba del uso de agentes de IA para desarrollar una aplicación. No tiene relación con
> Little One ni con quien lo creó, y no usa código ni arte del original.

## Descargas

Para usar MiAu, descarga el archivo de tu equipo y ábrelo. No hay que compilar nada.

| Tu equipo | Descarga |
|---|---|
| Windows 10 o más nuevo | [MiAu para Windows](../../releases/latest/download/MiAu-windows.exe) |
| Mac con chip Apple (M1 o posterior) | [MiAu para Mac Apple](../../releases/latest/download/MiAu-mac-apple.dmg) |
| Mac con procesador Intel | [MiAu para Mac Intel](../../releases/latest/download/MiAu-mac-intel.dmg) |
| Ubuntu, Debian, Mint | [MiAu .deb](../../releases/latest/download/MiAu-linux.deb) |
| Fedora, openSUSE | [MiAu .rpm](../../releases/latest/download/MiAu-linux.rpm) |
| Otro Linux | [MiAu AppImage](../../releases/latest/download/MiAu-linux.AppImage) |

En Mac, para saber el chip: menú de Apple → "Acerca de este Mac".

El sistema avisa que el autor es desconocido, porque el instalador no tiene un certificado de pago.

- **Windows:** en la pantalla "Windows protegió su PC", pulsa "Más información" y luego "Ejecutar de
  todas formas".
- **Mac:** el sistema pide dos permisos. Sigue [Permisos en Mac](#permisos-en-mac).
- **Linux:** necesita Ubuntu 22.04, Debian 12 o más nuevo, en una sesión X11. En Wayland, el sistema
  no entrega las teclas de otras ventanas. En el AppImage, marca antes el archivo como ejecutable.

### Mods

Los mods de ejemplo ya vienen en la aplicación, desactivados. Haz clic derecho en la mascota, elige
"Personalizar mascota…" y marca el mod en **Mods**.

Para usar el mod de otra persona, pulsa **Instalar mod…** y elige el archivo `.zip`. Instala solo
mods de personas en quienes confías. Para las razas: activa el mod **Razas**, pulsa **Perro** y elige
en **Raza**.

## Permisos en Mac

MiAu no tiene un certificado de pago de Apple. Por eso el Mac pide tu autorización, una vez. Las
imágenes son de un Mac en portugués.

**1. Abrir la aplicación.** Abre el `.dmg`, arrastra MiAu a Aplicaciones y ábrelo. El Mac avisa que
el elemento no se abrió. Pulsa **Aceptar**, y no "Trasladar a la papelera".

**2. Permitir la aplicación.** Abre el menú de Apple → Ajustes del Sistema → Privacidad y seguridad.
Baja hasta "Seguridad" y pulsa **Abrir de todos modos**.

<img src="docs/images/mac-ajustes.png" width="560" alt="Ajustes del Sistema, Privacidad y seguridad, con el botón Abrir de todos modos">

**3. Confirmar.** Pulsa otra vez **Abrir de todos modos**.

<img src="docs/images/mac-confirmar.png" width="220" alt="Aviso para abrir MiAu, con el botón Abrir de todos modos">

**4. Permitir las teclas.** Para escribir contigo, MiAu necesita saber que se pulsó una tecla. Pulsa
**Abrir Ajustes del Sistema** y activa MiAu en "Monitorización de entrada". Cierra MiAu (desde el
icono de la patita) y ábrelo de nuevo.

<img src="docs/images/mac-teclas.png" width="420" alt="Aviso de recepción de pulsaciones, con el botón Abrir Ajustes del Sistema">

Mira en [Privacidad](#privacidad) qué hace la aplicación con las teclas.

**Después de actualizar MiAu,** el Mac puede pedir todo de nuevo. Si la mascota no escribe con el
permiso activado, quita MiAu de la lista de "Monitorización de entrada" (botón −) y abre la
aplicación.

### La mascota dejó de escribir en Mac

El Mac puede dejar de entregar el teclado y el ratón a MiAu, aunque MiAu esté activado en
"Monitorización de entrada". La mascota se duerme y no despierta. Tras un minuto de uso, avisa en un
globo. Para arreglarlo:

1. Cierra MiAu desde el icono de la patita.
2. Abre Ajustes del Sistema → Privacidad y seguridad → Monitorización de entrada.
3. Selecciona MiAu y pulsa **−** para quitarlo. Desactivar y activar no basta.
4. Pulsa **+** y elige MiAu en Aplicaciones.
5. Abre MiAu de nuevo.

## Registros

Si algo falla, pulsa la patita → **Abrir carpeta de registros** y envía el archivo. El registro queda
solo en tu equipo y ocupa como máximo 1 MB. Anota la apertura, el cierre, los errores y la vuelta del
equipo tras una pausa. No anota teclas, ni su número, ni la posición del ratón.

## Qué hace la mascota

- Escribe cuando tú escribes y usa su ratón cuando usas el tuyo.
- Sigue el puntero con los ojos y se tumba sobre el teclado tras 30 s sin uso.
- Es gato o perro, con color y patrón para cada parte del cuerpo.
- Lleva gorro, gafas, pajarita y suéter. El teclado y el ratón también se cambian.
- Admite mods en Rust, JavaScript y Python, o solo con dibujos.
- Habla español, inglés, portugués, italiano y francés. Sigue el idioma del sistema. Para cambiarlo,
  usa **Idioma** en el menú. Con otro idioma del sistema, se abre en inglés.

## Privacidad

Para escribir contigo, MiAu lee el teclado y el ratón de todo el equipo. El nombre de la tecla solo
sirve para elegir la pata. No se guarda, no se registra y no se envía. La aplicación no usa la red.
Un mod no recibe las teclas ni la posición del puntero, y no tiene acceso a la red ni a archivos.

## Uso

- Arrastra con el botón izquierdo para moverla.
- Pasa el ratón sobre la cabeza un momento para acariciarla.
- Haz clic derecho, o usa el icono de la bandeja, para abrir el menú.
- En "Personalizar mascota…", elige gato o perro y el color y patrón de cada parte. "Personalizado"
  vuelve a tu última pintura.
- En la misma ventana, desliza **Tamaño** de 50% a 200%. El menú tiene cinco atajos.
- En la misma ventana, viste a la mascota, pinta cada pieza y activa los mods.
- Con "Clic a través" activado, usa la bandeja para desactivarlo.

Las opciones y la posición se guardan en `settings.json`, en la carpeta de configuración:

| Sistema | Carpeta |
|---|---|
| Linux | `~/.config/br.com.miau.app/` |
| Windows | `%APPDATA%\br.com.miau.app\` |
| macOS | `~/Library/Application Support/br.com.miau.app/` |

## Ejecutar desde el código

### Qué necesitas

En todos los sistemas: [Git](https://git-scm.com), [Rust](https://rustup.rs) estable y
[Node.js](https://nodejs.org) (la compilación usa la versión 24).

- **Debian/Ubuntu:**

      sudo apt install build-essential libwebkit2gtk-4.1-dev libxdo-dev \
        libayatana-appindicator3-dev librsvg2-dev libxtst-dev libxi-dev

- **Windows:** [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/),
  con "Desarrollo para el escritorio con C++". WebView2 ya viene en Windows 10 (1803) y posteriores.
- **macOS:** `xcode-select --install`.

Otras distribuciones Linux: consulta los
[requisitos de Tauri](https://v2.tauri.app/start/prerequisites/).

### Ejecutar

    git clone https://github.com/YuriTimafejn/miau.git
    cd miau
    npm install
    npm run tauri dev

### Compilar los instaladores

    npm run tauri build

Los mods de ejemplo van dentro de la aplicación. Los que tienen lógica se compilan antes, como
explica [docs/mods.en.md](docs/mods.en.md) (en inglés). Sin eso, la aplicación se compila sin ellos y
avisa.

La aplicación y los instaladores quedan en `target/release/`, los instaladores en `bundle/`. Cada
sistema genera solo sus propios instaladores.

### Pruebas

    cargo test -p miau-core -p miau-host
    npm test

## Mods

Un mod es una carpeta. Puede traer objetos, razas de perro y lógica. Todo mod empieza desactivado.
Los ejemplos vienen en la aplicación. Los tuyos van a la carpeta `mods/`, en la carpeta de
configuración, con el botón **Instalar mod…** o copiando la carpeta. Un mod tuyo con el nombre de un
ejemplo ocupa su lugar.

| Ejemplo | Qué hace | Lenguaje |
|---|---|---|
| [`racas`](examples/mods/racas) | cinco razas de perro | solo dibujos |
| [`carinho`](examples/mods/carinho) | la caricia pone un lazo | Rust |
| [`curtindo-um-som`](examples/mods/curtindo-um-som) | auriculares y baile | Rust |
| [`contador`](examples/mods/contador) | celebra cada 100 teclas | JavaScript |
| [`pausa`](examples/mods/pausa) | pide un descanso | Python |

- [Cómo crear mods](docs/mods.en.md) (en inglés): formato, avisos, pedidos, límites y compilación.
- [Cómo crear objetos](docs/items.en.md) (en inglés): ropa, accesorios, teclado y ratón.

## Estructura

- `core/`: comportamiento de la mascota, sin ventana ni sistema operativo.
- `src-tauri/`: ventana, lectura de teclado y ratón.
- `src/`: pantallas. `src/art/cat.svg` es el dibujo del gato y del perro. Los textos de cada idioma
  están en `src/i18n/`.
- `items/`: la ropa, los accesorios, el teclado y el ratón.
- `host/`: ejecuta la lógica de los mods, aislada.
- `examples/mods/`: los mods de ejemplo, que van dentro de la aplicación.
- `scripts/`: reúne los mods de ejemplo antes de compilar.

## Licencia

[MIT](LICENSE). Puedes usar, copiar, modificar y distribuir, manteniendo el aviso de derechos de
autor.
