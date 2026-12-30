# Miau

Gato de mesa que digita junto com você. Windows, macOS e Linux (X11).

## Dependências no Debian/Ubuntu

    sudo apt install libwebkit2gtk-4.1-dev libxdo-dev libayatana-appindicator3-dev librsvg2-dev libxtst-dev libxi-dev

## Rodar

    npm install
    npm run tauri dev

## Testes

    cargo test -p miau-core
    npm test

## Uso

- Arraste com o botão esquerdo para mover.
- Passe o mouse sobre a cabeça por um instante para fazer carinho.
- Clique com o botão direito, ou no ícone da bandeja, para abrir o menu.
- Em "Personalizar gato…", escolha a cor e o padrão de cada parte. "Personalizado" volta à sua última pintura.
- Na mesma janela, vista o gato com gorro, óculos, gravata e suéter, e pinte cada peça.
- Para criar itens, veja [docs/items.md](docs/items.md).
- Com "Clique atravessa" ligado, use a bandeja para desligar.
- O gato usa o mouse dele quando você usa o seu, e deita no teclado após 30 s sem uso.
- As opções e a posição ficam em `settings.json`, na pasta de configuração do app.

## Estrutura

- `core/`: comportamento do gato, sem janela nem sistema operacional.
- `src-tauri/`: janela, leitura de teclado e mouse.
- `src/art/cat.svg`: a arte. A designer edita este arquivo e mantém os `id` das camadas e os grupos `wear`.
- `items/`: as roupinhas e os acessórios do app.

## Licença

MIT. Veja [LICENSE](LICENSE).

## Instaladores

O workflow `build` testa e compila em Linux, Windows e macOS. Baixe os instaladores na página da execução, na aba Actions.
