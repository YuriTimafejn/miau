# MiAu

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md) · [Italiano](README.it.md) · [Français](README.fr.md)

> Questa traduzione è stata fatta dall'IA. Il testo originale è quello
> [portoghese](README.pt-BR.md). Anche le traduzioni dentro l'applicazione sono state fatte dall'IA.

Un animale da scrivania, gatto o cane, che scrive insieme a te. Windows, macOS e Linux (X11).

![Gli animali di MiAu: gatti, il meticcio caramello, le cinque razze e un gatto che dorme](docs/images/pets.png)

> **Questo progetto è una replica del concetto di [Little One](https://xiaozhilittleone.com/).**
> Visita e sostieni il progetto originale: l'idea è sua.
>
> MiAu è stato una prova d'uso di agenti di IA per sviluppare un'applicazione. Non ha legami con
> Little One né con chi lo ha creato, e non usa codice né disegni dell'originale.

## Download

Per usare MiAu, scarica il file per il tuo computer e aprilo. Non c'è niente da compilare.

| Il tuo computer | Scarica |
|---|---|
| Windows 10 o più recente | [MiAu per Windows](../../releases/latest/download/MiAu-windows.exe) |
| Mac con chip Apple (M1 o successivo) | [MiAu per Mac Apple](../../releases/latest/download/MiAu-mac-apple.dmg) |
| Mac con processore Intel | [MiAu per Mac Intel](../../releases/latest/download/MiAu-mac-intel.dmg) |
| Ubuntu, Debian, Mint | [MiAu .deb](../../releases/latest/download/MiAu-linux.deb) |
| Fedora, openSUSE | [MiAu .rpm](../../releases/latest/download/MiAu-linux.rpm) |
| Altro Linux | [MiAu AppImage](../../releases/latest/download/MiAu-linux.AppImage) |

Sul Mac, per sapere il chip: menu Apple → "Informazioni su questo Mac".

Il sistema avvisa che l'autore è sconosciuto, perché l'installer non ha un certificato a pagamento.

- **Windows:** nella schermata "PC protetto da Windows", clicca su "Ulteriori informazioni" e poi su
  "Esegui comunque".
- **Mac:** il sistema chiede due permessi. Segui [Permessi su Mac](#permessi-su-mac).
- **Linux:** serve Ubuntu 22.04, Debian 12 o più recente, in una sessione X11. Con Wayland il sistema
  non consegna i tasti delle altre finestre. Per l'AppImage, rendi prima il file eseguibile.

### Mod

Le mod di esempio sono già nell'applicazione, disattivate. Clicca con il destro sull'animale, scegli
"Personalizza animale…" e spunta la mod in **Mod**.

Per usare la mod di un'altra persona, clicca su **Installa mod…** e scegli il file `.zip`. Installa
solo mod di persone di cui ti fidi. Per le razze: attiva la mod **Razze**, clicca su **Cane** e scegli
in **Razza**.

## Permessi su Mac

MiAu non ha un certificato Apple a pagamento. Per questo il Mac chiede la tua autorizzazione, una
volta. Le immagini vengono da un Mac in portoghese.

**1. Aprire l'applicazione.** Apri il `.dmg`, trascina MiAu in Applicazioni e aprilo. Il Mac avvisa
che l'elemento non è stato aperto. Clicca su **OK**, e non su "Sposta nel Cestino".

**2. Consentire l'applicazione.** Apri il menu Apple → Impostazioni di Sistema → Privacy e sicurezza.
Scorri fino a "Sicurezza" e clicca su **Apri comunque**.

<img src="docs/images/mac-ajustes.png" width="560" alt="Impostazioni di Sistema, Privacy e sicurezza, con il pulsante Apri comunque">

**3. Confermare.** Clicca di nuovo su **Apri comunque**.

<img src="docs/images/mac-confirmar.png" width="220" alt="Avviso per aprire MiAu, con il pulsante Apri comunque">

**4. Consentire i tasti.** Per scrivere insieme a te, MiAu deve sapere che un tasto è stato premuto.
Clicca su **Apri Impostazioni di Sistema** e attiva MiAu in "Monitoraggio input". Chiudi MiAu
(dall'icona della zampa) e riaprilo.

<img src="docs/images/mac-teclas.png" width="420" alt="Avviso di ricezione dei tasti, con il pulsante Apri Impostazioni di Sistema">

Vedi in [Privacy](#privacy) che cosa fa l'applicazione con i tasti.

**Dopo aver aggiornato MiAu,** il Mac può chiedere tutto di nuovo. Se l'animale non scrive anche con
il permesso attivo, rimuovi MiAu dall'elenco di "Monitoraggio input" (pulsante −) e apri
l'applicazione.

### L'animale ha smesso di scrivere su Mac

Il Mac può smettere di consegnare tastiera e mouse a MiAu, anche con MiAu attivo in "Monitoraggio
input". L'animale si addormenta e non si sveglia. Dopo un minuto di uso, avvisa con un fumetto. Per
risolvere:

1. Chiudi MiAu dall'icona della zampa.
2. Apri Impostazioni di Sistema → Privacy e sicurezza → Monitoraggio input.
3. Seleziona MiAu e clicca su **−** per rimuoverlo. Disattivare e riattivare non basta.
4. Clicca su **+** e scegli MiAu in Applicazioni.
5. Riapri MiAu.

## Log

Se qualcosa non funziona, clicca sulla zampa → **Apri cartella dei log** e invia il file. Il log
resta solo sul tuo computer e occupa al massimo 1 MB. Registra apertura, chiusura, errori e il
ritorno del computer dopo una pausa. Non registra tasti, né il loro numero, né la posizione del mouse.

## Che cosa fa l'animale

- Scrive quando scrivi e usa il suo mouse quando usi il tuo.
- Segue il puntatore con gli occhi e si sdraia sulla tastiera dopo 30 s senza uso.
- È un gatto o un cane, con colore e motivo per ogni parte del corpo.
- Indossa berretto, occhiali, papillon e maglione. Si cambiano anche tastiera e mouse.
- Accetta mod in Rust, JavaScript e Python, o fatte solo di disegni.
- Parla italiano, inglese, portoghese, spagnolo e francese. Segue la lingua del sistema. Per
  cambiarla, usa **Lingua** nel menu. Con un'altra lingua di sistema, si apre in inglese.

## Privacy

Per scrivere insieme a te, MiAu legge la tastiera e il mouse di tutto il computer. Il nome del tasto
serve solo a scegliere la zampa. Non viene conservato, registrato o inviato. L'applicazione non usa
la rete. Una mod non riceve i tasti né la posizione del puntatore, e non ha accesso alla rete né ai
file.

## Uso

- Trascina con il tasto sinistro per spostarlo.
- Passa il mouse sulla testa per un istante per accarezzarlo.
- Clicca con il destro, o sull'icona nel vassoio, per aprire il menu.
- In "Personalizza animale…", scegli gatto o cane e il colore e motivo di ogni parte.
  "Personalizzato" torna alla tua ultima colorazione.
- Nella stessa finestra, sposta **Dimensione** dal 50% al 200%. Il menu ha cinque scorciatoie.
- Nella stessa finestra, vesti l'animale, colora ogni pezzo e attiva le mod.
- Con "Clic passante" attivo, usa il vassoio per disattivarlo.

Le opzioni e la posizione stanno in `settings.json`, nella cartella di configurazione:

| Sistema | Cartella |
|---|---|
| Linux | `~/.config/br.com.miau.app/` |
| Windows | `%APPDATA%\br.com.miau.app\` |
| macOS | `~/Library/Application Support/br.com.miau.app/` |

## Eseguire dal codice

### Che cosa serve

Su tutti i sistemi: [Git](https://git-scm.com), [Rust](https://rustup.rs) stabile e
[Node.js](https://nodejs.org) (la compilazione usa la versione 24).

- **Debian/Ubuntu:**

      sudo apt install build-essential libwebkit2gtk-4.1-dev libxdo-dev \
        libayatana-appindicator3-dev librsvg2-dev libxtst-dev libxi-dev

- **Windows:** [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/),
  con "Sviluppo di applicazioni desktop con C++". WebView2 è già in Windows 10 (1803) e successivi.
- **macOS:** `xcode-select --install`.

Altre distribuzioni Linux: vedi i
[prerequisiti di Tauri](https://v2.tauri.app/start/prerequisites/).

### Eseguire

    git clone https://github.com/YuriTimafejn/miau.git
    cd miau
    npm install
    npm run tauri dev

### Compilare gli installer

    npm run tauri build

Le mod di esempio vanno dentro l'applicazione. Quelle con logica si compilano prima, come spiega
[docs/mods.en.md](docs/mods.en.md) (in inglese). Altrimenti l'applicazione si compila senza e avvisa.

L'applicazione e gli installer stanno in `target/release/`, gli installer in `bundle/`. Ogni sistema
genera solo i propri installer.

### Test

    cargo test -p miau-core -p miau-host
    npm test

## Mod

Una mod è una cartella. Può contenere oggetti, razze di cane e logica. Ogni mod parte disattivata.
Gli esempi sono nell'applicazione. Le tue vanno nella cartella `mods/`, nella cartella di
configurazione, con il pulsante **Installa mod…** o copiando la cartella. Una tua mod con il nome di
un esempio prende il suo posto.

| Esempio | Che cosa fa | Linguaggio |
|---|---|---|
| [`racas`](examples/mods/racas) | cinque razze di cane | solo disegni |
| [`carinho`](examples/mods/carinho) | la carezza mette un fiocco | Rust |
| [`curtindo-um-som`](examples/mods/curtindo-um-som) | cuffie e ballo | Rust |
| [`contador`](examples/mods/contador) | festeggia ogni 100 tasti | JavaScript |
| [`pausa`](examples/mods/pausa) | chiede una pausa | Python |

- [Come creare mod](docs/mods.en.md) (in inglese): formato, eventi, richieste, limiti e compilazione.
- [Come creare oggetti](docs/items.en.md) (in inglese): vestiti, accessori, tastiera e mouse.

## Struttura

- `core/`: comportamento dell'animale, senza finestra né sistema operativo.
- `src-tauri/`: finestra, lettura di tastiera e mouse.
- `src/`: schermate. `src/art/cat.svg` è il disegno del gatto e del cane. I testi di ogni lingua
  stanno in `src/i18n/`.
- `items/`: vestiti, accessori, tastiera e mouse.
- `host/`: esegue la logica delle mod, isolata.
- `examples/mods/`: le mod di esempio, che vanno dentro l'applicazione.
- `scripts/`: raccoglie le mod di esempio prima di compilare.

## Licenza

[MIT](LICENSE). Puoi usare, copiare, modificare e distribuire, mantenendo l'avviso di copyright.
