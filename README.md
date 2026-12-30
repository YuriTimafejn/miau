# Miau

Gato de mesa que digita junto com você. Windows, macOS e Linux (X11).

## Dependências no Debian/Ubuntu

    sudo apt install libwebkit2gtk-4.1-dev libxdo-dev libayatana-appindicator3-dev librsvg2-dev libxtst-dev libxi-dev

## Rodar

    npm install
    npm run tauri dev

## Testes

    cargo test -p miau-core

## Uso (protótipo)

- Arraste com o botão esquerdo para mover.
- Clique com o botão direito para alternar entre vetor e pixel art.
- O gato usa o mouse dele quando você usa o seu, e deita no teclado após 30 s sem uso.

## Estrutura

- `core/`: comportamento do gato, sem janela nem sistema operacional.
- `src-tauri/`: janela, leitura de teclado e mouse.
- `src/art/cat.svg`: a arte. A designer edita este arquivo e mantém os `id` das camadas.

## Licença

MIT. Veja [LICENSE](LICENSE).
