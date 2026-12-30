# MiAu

Pet de mesa, gato ou cachorro, que digita junto com você. Windows, macOS e Linux (X11).

![Os pets do MiAu: gatos, o vira-lata caramelo, as cinco raças e um gato dormindo](docs/images/pets.png)

> **Este projeto é uma réplica do conceito do [Little One](https://xiaozhilittleone.com/).**
> Visite e prestigie o projeto original: a ideia é dele.
>
> O MiAu foi um teste de uso de agentes de IA para desenvolver um aplicativo. Ele não tem ligação
> com o Little One nem com quem o criou, e não usa código nem arte do original.

## Downloads

Para usar o MiAu, baixe o arquivo do seu computador e abra. Não precisa compilar nada.

| Seu computador | Baixe |
|---|---|
| Windows 10 ou mais novo | [MiAu para Windows](../../releases/download/v0.1.0/MiAu-windows.exe) |
| Mac com chip Apple (M1 em diante) | [MiAu para Mac Apple](../../releases/download/v0.1.0/MiAu-mac-apple.dmg) |
| Mac com processador Intel | [MiAu para Mac Intel](../../releases/download/v0.1.0/MiAu-mac-intel.dmg) |
| Ubuntu, Debian, Mint | [MiAu .deb](../../releases/download/v0.1.0/MiAu-linux.deb) |
| Fedora, openSUSE | [MiAu .rpm](../../releases/download/v0.1.0/MiAu-linux.rpm) |
| Outro Linux | [MiAu AppImage](../../releases/download/v0.1.0/MiAu-linux.AppImage) |

No Mac, para saber o chip: menu da maçã → "Sobre Este Mac".

O sistema avisa que o autor é desconhecido, porque o instalador não tem certificado pago.

- **Windows:** na tela "O Windows protegeu o seu computador", clique em "Mais informações" e em
  "Executar assim mesmo".
- **Mac:** abra o arquivo e arraste o MiAu para Aplicativos. Abra o MiAu. Se o Mac bloquear, vá em
  Ajustes do Sistema → Privacidade e Segurança → "Abrir Mesmo Assim". Para o pet digitar junto,
  libere o MiAu em "Monitoramento de Entrada" (ou "Acessibilidade") e abra o app de novo.
- **Linux:** precisa de Ubuntu 22.04, Debian 12 ou mais novo, em sessão X11. No Wayland, o sistema não entrega as teclas de outras janelas.
  No AppImage, marque o arquivo como executável antes de abrir.

### Mods prontos

Baixe o [pacote de mods](../../releases/download/v0.1.0/MiAu-mods.zip), com as cinco raças de cachorro e os outros exemplos.

1. No MiAu, clique com o botão direito no pet e em "Personalizar pet…". A pasta de mods aparece na
   janela.
2. Extraia o pacote dentro dessa pasta.
3. Feche e abra a janela, e ligue o mod.

## O que o pet faz

- Digita quando você digita e usa o mouse dele quando você usa o seu.
- Segue o ponteiro com os olhos e deita no teclado após 30 s sem uso.
- É gato ou cachorro, com cor e padrão por parte do corpo.
- Veste gorro, óculos, gravata e suéter. Teclado e mouse também se trocam.
- Aceita mods em Rust, JavaScript e Python, ou só com desenhos.

## Privacidade

Para digitar junto, o MiAu lê o teclado e o mouse do computador todo. O nome da tecla serve somente
para escolher a pata. Ele não é guardado, nem registrado, nem enviado. O app não usa a rede. Um mod
não recebe as teclas nem a posição do ponteiro, e não tem acesso à rede nem a arquivos.

## Uso

- Arraste com o botão esquerdo para mover.
- Passe o mouse sobre a cabeça por um instante para fazer carinho.
- Clique com o botão direito, ou no ícone da bandeja, para abrir o menu.
- Em "Personalizar pet…", escolha gato ou cachorro e a cor e o padrão de cada parte.
  "Personalizado" volta à sua última pintura.
- Na mesma janela, vista o pet, pinte cada peça e ligue os mods.
- Com "Clique atravessa" ligado, use a bandeja para desligar.

As opções e a posição ficam em `settings.json`, na pasta de configuração do app:

| Sistema | Pasta |
|---|---|
| Linux | `~/.config/br.com.miau.app/` |
| Windows | `%APPDATA%\br.com.miau.app\` |
| macOS | `~/Library/Application Support/br.com.miau.app/` |

## Rodar a partir do código

### O que é necessário

Em todos os sistemas: [Git](https://git-scm.com), [Rust](https://rustup.rs) estável e
[Node.js](https://nodejs.org) (o build usa a versão 24).

- **Debian/Ubuntu:**

      sudo apt install build-essential libwebkit2gtk-4.1-dev libxdo-dev \
        libayatana-appindicator3-dev librsvg2-dev libxtst-dev libxi-dev

- **Windows:** [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/),
  com "Desenvolvimento para desktop com C++". O WebView2 já vem no Windows 10 (1803) e mais novos.
- **macOS:** `xcode-select --install`.

Outras distribuições Linux: veja os
[pré-requisitos do Tauri](https://v2.tauri.app/start/prerequisites/).

### Rodar

    git clone https://github.com/YuriTimafejn/miau.git
    cd miau
    npm install
    npm run tauri dev

### Compilar os instaladores

    npm run tauri build

O app compilado e os instaladores ficam em `target/release/`, os instaladores em `bundle/`. Cada
sistema gera somente os próprios instaladores.

### Testes

    cargo test -p miau-core -p miau-host
    npm test

## Mods

Um mod é uma pasta em `mods/`, dentro da pasta de configuração do app. Ele pode trazer itens, raças
de cachorro e lógica. Todo mod começa desligado.

Os instaladores não incluem os mods. O [pacote de mods](#mods-prontos) traz os exemplos prontos.
Para usar um exemplo do código, copie a pasta dele para `mods/`, reabra
"Personalizar pet…" e ligue o mod. O mais simples é o [Raças](examples/mods/racas), com Lulu da
Pomerânia, Pinscher, Shiba, Labrador e Border Collie. Ele não precisa ser compilado.

| Exemplo | O que faz | Linguagem |
|---|---|---|
| [`racas`](examples/mods/racas) | cinco raças de cachorro | só desenhos |
| [`carinho`](examples/mods/carinho) | o carinho veste um laço | Rust |
| [`curtindo-um-som`](examples/mods/curtindo-um-som) | fones de ouvido e dança | Rust |
| [`contador`](examples/mods/contador) | comemora a cada 100 teclas | JavaScript |
| [`pausa`](examples/mods/pausa) | pede uma pausa | Python |

- [Como criar mods](docs/mods.md): formato, avisos, pedidos, limites e como compilar.
- [Como criar itens](docs/items.md): roupas, acessórios, teclado e mouse.

## Estrutura

- `core/`: comportamento do pet, sem janela nem sistema operacional.
- `src-tauri/`: janela, leitura de teclado e mouse.
- `src/`: telas. `src/art/cat.svg` é a arte do gato e do cachorro. Os grupos `feline` e `canine` são
  o que muda entre eles. Quem editar a arte mantém os `id` das camadas e os grupos `wear`.
- `items/`: as roupinhas, os acessórios, o teclado e o mouse do app.
- `host/`: roda a lógica dos mods, isolada.
- `examples/mods/`: os mods de exemplo.

## Licença

[MIT](LICENSE). Você pode usar, copiar, alterar e distribuir, mantendo o aviso de direitos autorais.
