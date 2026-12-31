# MiAu

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md) · [Italiano](README.it.md) · [Français](README.fr.md)

> Cette traduction a été faite par une IA. Le texte original est la version
> [portugaise](README.pt-BR.md). Les traductions dans l'application ont aussi été faites par une IA.

Un animal de bureau, chat ou chien, qui tape avec vous. Windows, macOS et Linux (X11).

![Les animaux de MiAu : des chats, le bâtard caramel, les cinq races et un chat endormi](docs/images/pets.png)

> **Ce projet est une réplique du concept de [Little One](https://xiaozhilittleone.com/).**
> Visitez et soutenez le projet original : l'idée est la sienne.
>
> MiAu a été un essai d'agents d'IA pour développer une application. Il n'a aucun lien avec Little One
> ni avec son auteur, et n'utilise ni code ni dessins de l'original.

## Téléchargements

Pour utiliser MiAu, téléchargez le fichier de votre ordinateur et ouvrez-le. Rien à compiler.

| Votre ordinateur | Télécharger |
|---|---|
| Windows 10 ou plus récent | [MiAu pour Windows](../../releases/latest/download/MiAu-windows.exe) |
| Mac avec puce Apple (M1 ou plus) | [MiAu pour Mac Apple](../../releases/latest/download/MiAu-mac-apple.dmg) |
| Mac avec processeur Intel | [MiAu pour Mac Intel](../../releases/latest/download/MiAu-mac-intel.dmg) |
| Ubuntu, Debian, Mint | [MiAu .deb](../../releases/latest/download/MiAu-linux.deb) |
| Fedora, openSUSE | [MiAu .rpm](../../releases/latest/download/MiAu-linux.rpm) |
| Autre Linux | [MiAu AppImage](../../releases/latest/download/MiAu-linux.AppImage) |

Sur Mac, pour connaître la puce : menu Apple → « À propos de ce Mac ».

Le système signale un auteur inconnu, car l'installateur n'a pas de certificat payant.

- **Windows :** sur l'écran « Windows a protégé votre ordinateur », cliquez sur « Informations
  complémentaires » puis « Exécuter quand même ».
- **Mac :** le système demande deux autorisations. Suivez [Autorisations sur Mac](#autorisations-sur-mac).
- **Linux :** il faut Ubuntu 22.04, Debian 12 ou plus récent, en session X11. Sous Wayland, le système
  ne transmet pas les touches des autres fenêtres. Pour l'AppImage, rendez d'abord le fichier
  exécutable.

### Mods

Les mods d'exemple sont déjà dans l'application, désactivés. Faites un clic droit sur l'animal,
choisissez « Personnaliser l’animal… » et cochez le mod sous **Mods**.

Pour utiliser le mod de quelqu'un d'autre, cliquez sur **Installer un mod…** et choisissez le fichier
`.zip`. N'installez que des mods de personnes de confiance. Pour les races : activez le mod
**Races**, cliquez sur **Chien** et choisissez sous **Race**.

## Autorisations sur Mac

MiAu n'a pas de certificat Apple payant. Le Mac demande donc votre accord, une fois. Les images
viennent d'un Mac en portugais.

**1. Ouvrir l'application.** Ouvrez le `.dmg`, glissez MiAu dans Applications et ouvrez-le. Le Mac
indique que l'élément n'a pas été ouvert. Cliquez sur **OK**, et non sur « Placer dans la corbeille ».

**2. Autoriser l'application.** Ouvrez le menu Apple → Réglages Système → Confidentialité et sécurité.
Descendez jusqu'à « Sécurité » et cliquez sur **Ouvrir quand même**.

<img src="docs/images/mac-ajustes.png" width="560" alt="Réglages Système, Confidentialité et sécurité, avec le bouton Ouvrir quand même">

**3. Confirmer.** Cliquez à nouveau sur **Ouvrir quand même**.

<img src="docs/images/mac-confirmar.png" width="220" alt="Alerte d'ouverture de MiAu, avec le bouton Ouvrir quand même">

**4. Autoriser les touches.** Pour taper avec vous, MiAu doit savoir qu'une touche a été enfoncée.
Cliquez sur **Ouvrir Réglages Système** et activez MiAu sous « Surveillance de l’entrée ». Quittez
MiAu (par l'icône de la patte) et rouvrez-le.

<img src="docs/images/mac-teclas.png" width="420" alt="Alerte de réception des frappes, avec le bouton Ouvrir Réglages Système">

Voyez dans [Confidentialité](#confidentialité) ce que l'application fait des touches.

**Après une mise à jour de MiAu,** le Mac peut tout redemander. Si l'animal ne tape pas alors que
l'autorisation est active, retirez MiAu de la liste « Surveillance de l’entrée » (bouton −) et ouvrez
l'application.

### L'animal ne tape plus sur Mac

Le Mac peut cesser de transmettre le clavier et la souris à MiAu, même avec MiAu activé sous
« Surveillance de l’entrée ». L'animal s'endort et ne se réveille pas. Après une minute
d'utilisation, il le signale dans une bulle. Pour réparer :

1. Quittez MiAu par l'icône de la patte.
2. Ouvrez Réglages Système → Confidentialité et sécurité → Surveillance de l’entrée.
3. Sélectionnez MiAu et cliquez sur **−** pour le retirer. Désactiver puis réactiver ne suffit pas.
4. Cliquez sur **+** et choisissez MiAu dans Applications.
5. Rouvrez MiAu.

## Journaux

En cas de problème, cliquez sur la patte → **Ouvrir le dossier des journaux** et envoyez le fichier.
Le journal reste sur votre ordinateur et pèse au plus 1 Mo. Il note l'ouverture, la fermeture, les
erreurs et le retour de l'ordinateur après une pause. Il ne note ni touches, ni leur nombre, ni la
position de la souris.

## Ce que fait l'animal

- Il tape quand vous tapez et utilise sa souris quand vous utilisez la vôtre.
- Il suit le pointeur des yeux et se couche sur le clavier après 30 s sans usage.
- C'est un chat ou un chien, avec couleur et motif pour chaque partie du corps.
- Il porte bonnet, lunettes, nœud papillon et pull. Le clavier et la souris se changent aussi.
- Il accepte des mods en Rust, JavaScript et Python, ou faits uniquement de dessins.
- Il parle français, anglais, portugais, espagnol et italien. Il suit la langue du système. Pour en
  changer, utilisez **Langue** dans le menu. Avec une autre langue système, il s'ouvre en anglais.

## Confidentialité

Pour taper avec vous, MiAu lit le clavier et la souris de tout l'ordinateur. Le nom de la touche sert
seulement à choisir la patte. Il n'est ni gardé, ni enregistré, ni envoyé. L'application n'utilise pas
le réseau. Un mod ne reçoit ni les touches ni la position du pointeur, et n'a accès ni au réseau ni
aux fichiers.

## Utilisation

- Faites glisser avec le bouton gauche pour le déplacer.
- Passez la souris sur sa tête un instant pour le caresser.
- Clic droit, ou icône de la zone de notification, pour ouvrir le menu.
- Dans « Personnaliser l’animal… », choisissez chat ou chien et la couleur et le motif de chaque
  partie. « Personnalisé » revient à votre dernière peinture.
- Dans la même fenêtre, réglez **Taille** de 50 % à 200 %. Le menu a cinq raccourcis.
- Dans la même fenêtre, habillez l'animal, teignez chaque pièce et activez les mods.
- Avec « Clic traversant » activé, utilisez l'icône pour le désactiver.

Les options et la position sont dans `settings.json`, dans le dossier de configuration :

| Système | Dossier |
|---|---|
| Linux | `~/.config/br.com.miau.app/` |
| Windows | `%APPDATA%\br.com.miau.app\` |
| macOS | `~/Library/Application Support/br.com.miau.app/` |

## Lancer depuis le code

### Ce qu'il faut

Sur tous les systèmes : [Git](https://git-scm.com), [Rust](https://rustup.rs) stable et
[Node.js](https://nodejs.org) (la compilation utilise la version 24).

- **Debian/Ubuntu :**

      sudo apt install build-essential libwebkit2gtk-4.1-dev libxdo-dev \
        libayatana-appindicator3-dev librsvg2-dev libxtst-dev libxi-dev

- **Windows :** [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/),
  avec « Développement Desktop en C++ ». WebView2 est déjà dans Windows 10 (1803) et suivants.
- **macOS :** `xcode-select --install`.

Autres distributions Linux : voir les
[prérequis de Tauri](https://v2.tauri.app/start/prerequisites/).

### Lancer

    git clone https://github.com/YuriTimafejn/miau.git
    cd miau
    npm install
    npm run tauri dev

### Compiler les installateurs

    npm run tauri build

Les mods d'exemple vont dans l'application. Ceux qui ont une logique se compilent avant, comme
l'explique [docs/mods.en.md](docs/mods.en.md) (en anglais). Sinon l'application se compile sans eux et
le signale.

L'application et les installateurs sont dans `target/release/`, les installateurs sous `bundle/`.
Chaque système ne produit que ses propres installateurs.

### Tests

    cargo test -p miau-core -p miau-host
    npm test

## Mods

Un mod est un dossier. Il peut apporter des objets, des races de chien et une logique. Tout mod est
désactivé au départ. Les exemples sont dans l'application. Les vôtres vont dans le dossier `mods/`, dans
le dossier de configuration, avec le bouton **Installer un mod…** ou en copiant le dossier. Un de vos
mods portant le nom d'un exemple prend sa place.

| Exemple | Ce qu'il fait | Langage |
|---|---|---|
| [`racas`](examples/mods/racas) | cinq races de chien | dessins seuls |
| [`carinho`](examples/mods/carinho) | la caresse met un nœud | Rust |
| [`curtindo-um-som`](examples/mods/curtindo-um-som) | casque et danse | Rust |
| [`contador`](examples/mods/contador) | fête toutes les 100 touches | JavaScript |
| [`pausa`](examples/mods/pausa) | demande une pause | Python |

- [Créer des mods](docs/mods.en.md) (en anglais) : format, événements, demandes, limites, compilation.
- [Créer des objets](docs/items.en.md) (en anglais) : vêtements, accessoires, clavier et souris.

## Structure

- `core/` : comportement de l'animal, sans fenêtre ni système d'exploitation.
- `src-tauri/` : fenêtre, lecture du clavier et de la souris.
- `src/` : écrans. `src/art/cat.svg` est le dessin du chat et du chien. Les textes de chaque langue
  sont dans `src/i18n/`.
- `items/` : vêtements, accessoires, clavier et souris.
- `host/` : exécute la logique des mods, isolée.
- `examples/mods/` : les mods d'exemple, inclus dans l'application.
- `scripts/` : rassemble les mods d'exemple avant de compiler.

## Licence

[MIT](LICENSE). Vous pouvez utiliser, copier, modifier et distribuer, en gardant la mention de droits
d'auteur.
