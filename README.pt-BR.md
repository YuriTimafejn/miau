# MiAu

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md) · [Italiano](README.it.md) · [Français](README.fr.md)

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
| Windows 10 ou mais novo | [MiAu para Windows](../../releases/latest/download/MiAu-windows.exe) |
| Mac com chip Apple (M1 em diante) | [MiAu para Mac Apple](../../releases/latest/download/MiAu-mac-apple.dmg) |
| Mac com processador Intel | [MiAu para Mac Intel](../../releases/latest/download/MiAu-mac-intel.dmg) |
| Ubuntu, Debian, Mint | [MiAu .deb](../../releases/latest/download/MiAu-linux.deb) |
| Fedora, openSUSE | [MiAu .rpm](../../releases/latest/download/MiAu-linux.rpm) |
| Outro Linux | [MiAu AppImage](../../releases/latest/download/MiAu-linux.AppImage) |

No Mac, para saber o chip: menu da maçã → "Sobre Este Mac".

O sistema avisa que o autor é desconhecido, porque o instalador não tem certificado pago.

- **Windows:** na tela "O Windows protegeu o seu computador", clique em "Mais informações" e em
  "Executar assim mesmo".
- **Mac:** o sistema pede duas permissões. Siga o passo a passo em
  [Permissões no Mac](#permissões-no-mac).
- **Linux:** precisa de Ubuntu 22.04, Debian 12 ou mais novo, em sessão X11. No Wayland, o sistema não entrega as teclas de outras janelas.
  No AppImage, marque o arquivo como executável antes de abrir.

### Mods

Os mods de exemplo já vêm no app, desligados. No pet, clique com o botão direito, escolha
"Personalizar pet…" e marque o mod em **Mods**.

Para usar um mod de outra pessoa, clique em **Instalar mod…** e escolha o arquivo `.zip`. Instale
somente mods de quem você confia. Para as raças: ligue o mod **Raças**, clique em **Cachorro** e
escolha em **Raça**.

## Permissões no Mac

O MiAu não tem certificado pago da Apple. Por isso o Mac pede sua autorização, uma vez.

**1. Abrir o app.** Abra o `.dmg`, arraste o MiAu para Aplicativos e abra. O Mac avisa que o item
não foi aberto. Clique em **OK**, e não em "Mover para o Lixo".

**2. Liberar o app.** Abra o menu da maçã → Ajustes do Sistema → Privacidade e Segurança. Desça até
"Segurança" e clique em **Abrir Mesmo Assim**.

<img src="docs/images/mac-ajustes.png" width="560" alt="Ajustes do Sistema, Privacidade e Segurança, com o botão Abrir Mesmo Assim">

**3. Confirmar.** Clique outra vez em **Abrir Mesmo Assim**.

<img src="docs/images/mac-confirmar.png" width="220" alt="Aviso Abrir o Item MiAu, com o botão Abrir Mesmo Assim">

**4. Permitir as teclas.** Para o pet digitar junto, o MiAu precisa saber que uma tecla foi apertada.
Clique em **Abrir Ajustes do Sistema** e ligue o MiAu em "Monitoramento de Entrada". Feche o MiAu
(pelo ícone da patinha) e abra de novo.

<img src="docs/images/mac-teclas.png" width="420" alt="Aviso Recebimento de Acionamento de Tecla, com o botão Abrir Ajustes do Sistema">

Veja em [Privacidade](#privacidade) o que o app faz com as teclas.

**Depois de atualizar o MiAu,** o Mac pode pedir tudo de novo. Se o pet não digitar com a permissão
já ligada, remova o MiAu da lista de "Monitoramento de Entrada" (botão −) e abra o app.

### O pet parou de digitar no Mac

O Mac pode deixar de entregar o teclado e o mouse ao MiAu, mesmo com o MiAu ligado em
"Monitoramento de Entrada". O pet dorme e não acorda. Depois de um minuto de uso, ele avisa em um
balão. Para resolver:

1. Feche o MiAu pelo ícone da patinha.
2. Abra Ajustes do Sistema → Privacidade e Segurança → Monitoramento de Entrada.
3. Selecione o MiAu e clique em **−** para remover. Só desligar e ligar não basta.
4. Clique em **+** e escolha o MiAu em Aplicativos.
5. Abra o MiAu de novo.

## Logs

Se algo falhar, clique na patinha → **Abrir pasta de logs** e envie o arquivo. O log fica só no seu
computador e tem no máximo 1 MB. Ele registra abertura, fechamento, erros e a volta do computador
após uma pausa. Ele não registra teclas, contagem de teclas nem a posição do mouse.

## O que o pet faz

- Digita quando você digita e usa o mouse dele quando você usa o seu.
- Segue o ponteiro com os olhos e deita no teclado após 30 s sem uso.
- É gato ou cachorro, com cor e padrão por parte do corpo.
- Veste gorro, óculos, gravata e suéter. Teclado e mouse também se trocam.
- Aceita mods em Rust, JavaScript e Python, ou só com desenhos.
- Fala português, inglês, espanhol, italiano e francês. Ele segue o idioma do sistema. Para trocar,
  use **Idioma** no menu. Se o sistema usar outro idioma, o app abre em inglês.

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
- Na mesma janela, arraste **Tamanho**, de 50% a 200%. O menu tem cinco atalhos.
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

Os mods de exemplo vão dentro do app. Os que têm lógica precisam ser compilados antes, como explica
[docs/mods.md](docs/mods.md). Sem isso, o app compila sem eles e avisa.

O app compilado e os instaladores ficam em `target/release/`, os instaladores em `bundle/`. Cada
sistema gera somente os próprios instaladores.

### Testes

    cargo test -p miau-core -p miau-host
    npm test

## Mods

Um mod é uma pasta. Ele pode trazer itens, raças de cachorro e lógica. Todo mod começa desligado.
Os exemplos abaixo vêm no app. Os seus vão para a pasta `mods/`, na pasta de configuração, pelo
botão **Instalar mod…** ou copiando a pasta. Um mod seu com o nome de um exemplo toma o lugar dele.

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
- `examples/mods/`: os mods de exemplo, que vão dentro do app.
- `scripts/`: junta os mods de exemplo antes de compilar.

## Licença

[MIT](LICENSE). Você pode usar, copiar, alterar e distribuir, mantendo o aviso de direitos autorais.
