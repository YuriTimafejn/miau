# MiAu

Pet de mesa, gato ou cachorro, que digita junto com você. Windows, macOS e Linux (X11).

## Dependências no Debian/Ubuntu

    sudo apt install libwebkit2gtk-4.1-dev libxdo-dev libayatana-appindicator3-dev librsvg2-dev libxtst-dev libxi-dev

## Rodar

    npm install
    npm run tauri dev

## Testes

    cargo test -p miau-core -p miau-host
    npm test

## Uso

- Arraste com o botão esquerdo para mover.
- Passe o mouse sobre a cabeça por um instante para fazer carinho.
- Clique com o botão direito, ou no ícone da bandeja, para abrir o menu.
- Em "Personalizar pet…", escolha gato ou cachorro e a cor e o padrão de cada parte. "Personalizado" volta à sua última pintura.
- Na mesma janela, vista o pet com gorro, óculos, gravata e suéter, e pinte cada peça.
- Para criar itens, veja [docs/items.md](docs/items.md). Teclado e mouse também são itens.
- Os mods são ligados na mesma janela. Para criar um, veja [docs/mods.md](docs/mods.md).
- Com "Clique atravessa" ligado, use a bandeja para desligar.
- O pet usa o mouse dele quando você usa o seu, e deita no teclado após 30 s sem uso.
- As opções e a posição ficam em `settings.json`, na pasta de configuração do app.

## Estrutura

- `core/`: comportamento do pet, sem janela nem sistema operacional.
- `src-tauri/`: janela, leitura de teclado e mouse.
- `src/art/cat.svg`: a arte do gato e do cachorro. Os grupos `feline` e `canine` são o que muda entre eles. A designer edita este arquivo e mantém os `id` das camadas e os grupos `wear`.
- `items/`: as roupinhas, os acessórios, o teclado e o mouse do app.
- `host/`: roda a lógica dos mods, isolada.
- `examples/mods/`: mods de exemplo, em Rust, JavaScript e Python, e as raças de cachorro.

## Licença

MIT. Veja [LICENSE](LICENSE).

## Instaladores

O workflow `build` testa e compila em Linux, Windows e macOS. Baixe os instaladores na página da execução, na aba Actions.

Os instaladores não têm certificado pago. O sistema avisa que o autor é desconhecido.

- **Windows 10 ou mais novo:** use o `-setup.exe`. No aviso do SmartScreen, clique em "Mais informações" e em "Executar assim mesmo".
- **macOS:** `aarch64.dmg` para chip Apple, `x64.dmg` para Intel. Arraste o MiAu para Aplicativos e abra. No bloqueio, vá em Ajustes do Sistema → Privacidade e Segurança → "Abrir Mesmo Assim". Para o pet digitar junto, libere o MiAu em "Monitoramento de Entrada" (ou "Acessibilidade") e abra o app de novo.
- **Linux (X11):** `.deb`, `.rpm` ou `.AppImage`.

Os instaladores não incluem os mods. Copie a pasta do mod para a pasta de mods, mostrada na janela "Personalizar pet".
