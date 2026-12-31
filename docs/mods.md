# Como criar mods

[English](mods.en.md) · Português

Um mod é uma pasta. O nome da pasta é o identificador: letras minúsculas, números e hífen.

```
meu-mod/
  mod.json      nome, autor e descrição
  plugin.wasm   a lógica (opcional)
  items/        itens do mod (opcional), no formato de items.md
  breeds/       raças de cachorro (opcional)
```

Copie a pasta para a pasta `mods` do MiAu (dentro da [pasta de configuração](../README.pt-BR.md#uso)) e
reabra a janela "Personalizar pet…". Todo mod começa desligado.

Se o seu mod tem o mesmo nome de um mod que vem no app, vale o seu. Se a `api` dele for menor que a
do mod do app, vale o do app: assim uma cópia antiga não esconde a versão nova.

## Distribuir um mod

Compacte a pasta do mod em um `.zip`. A pessoa clica em **Instalar mod…** e escolhe o arquivo. Um
`.zip` pode levar vários mods, um por pasta. Instalar de novo troca a versão anterior e desliga o
mod, até a pessoa ligar outra vez. O limite é de 128 MB descompactados e 2000 arquivos.

Um mod só com `items/` serve para trocar teclado, mouse ou roupas. O nome da pasta
identifica o mod: se você o mudar, a pessoa perde a ativação e as cores escolhidas.

```json
{ "api": 1, "name": "Carinho com laço", "author": "MiAu", "description": "O que o mod faz." }
```

`api` é a versão dos avisos e pedidos que o mod usa. A mais nova é a `4`, que criou os textos por
idioma. A `3` criou as raças e a `2` criou `dance` e `stop_dancing`. Use `1` se o mod não precisa de
nada disso. Um MiAu mais antigo recusa um mod de versão maior.

## Textos em vários idiomas

Um texto pode ser simples ou ter uma versão por idioma:

```json
{ "api": 4, "name": { "en": "Party", "pt": "Festa" }, "description": "Igual em todos os idiomas." }
```

- Os idiomas são `pt`, `en`, `es`, `it` e `fr`. Se faltar o idioma da pessoa, aparece o inglês.
- Vale para `name` e `description` do mod, `name` e `label` dos itens, `name` das raças e das
  pelagens, e o `text` do pedido `say`.
- O mod não sabe qual idioma a pessoa usa. Ele manda todos, e o app escolhe.
- Um mod com textos por idioma declara `"api": 4`.

## Raças de cachorro

Cada pasta em `breeds/` é uma raça. O nome segue a mesma regra do nome do mod.

```
breeds/shiba/
  breed.json          nome e pelagens usuais
  front.svg           orelhas e focinho (obrigatório)
  sleeping-front.svg  o mesmo, com o cachorro dormindo (obrigatório)
  behind.svg          atrás da cabeça, como uma juba
  markings.svg        manchas na cara, por baixo dos olhos
  tail.svg            rabo
  sleeping-behind.svg
  sleeping-markings.svg
```

```json
{ "name": "Shiba", "coats": [{ "name": "Ruivo", "ears": "#d9863f", "body": "#d9863f",
  "tail_tip": "#f7e6cc", "paws": "#f7e6cc", "chest": "#f7e6cc", "eyes": "#3b261c" }] }
```

- De 1 a 8 pelagens. A primeira é a que o cachorro recebe quando a pessoa escolhe a raça.
- O desenho usa o mesmo `viewBox` de 240x200 dos itens. A cabeça é uma elipse com centro em 120,76
  e raios 64x50. Dormindo, o centro é 77,134 e os raios, 46x34. O app desenha o corpo, a cabeça, os
  olhos e as patas, então os itens servem em todas as raças.
- Para seguir a pelagem escolhida, use `var(--ears)`, `var(--body)`, `var(--tail)`, `var(--paws)`,
  `var(--belly)` (peito e focinho), `var(--line)` e `var(--pink)`. A classe `outline` faz o
  contorno, `muzzle` o focinho e `muzzle-line` a boca.
- Os padrões listrado e malhado das orelhas e do rabo não se aplicam às raças.
- Um mod com raças declara `"api": 3`.

O exemplo é [`examples/mods/racas`](../examples/mods/racas), com cinco raças. Ele não precisa ser
compilado: copie a pasta para `mods/racas/`.

## Lógica

`plugin.wasm` é um plugin do [Extism](https://extism.org). Ele exporta a função `on_event`. A função
recebe um aviso em JSON e devolve uma lista de pedidos em JSON, ou nada.

### Avisos

| JSON | Quando |
|---|---|
| `{"kind":"start"}` | o mod foi ligado, ou o app abriu com ele ligado |
| `{"kind":"tap","hand":"left"}` | uma tecla. O mod sabe somente qual pata bateu |
| `{"kind":"click","button":"right"}` | um clique |
| `{"kind":"petted"}` | carinho |
| `{"kind":"sleep"}` e `{"kind":"wake"}` | o gato dormiu ou acordou |
| `{"kind":"minute","hour":14,"minute":5}` | uma vez por minuto, com a hora local |

**Ignore os avisos e os campos que você não conhece.** Versões novas do MiAu podem criar outros.
O que um mod faz o gato fazer não é avisado a nenhum mod.

Um mod nunca recebe quais teclas foram digitadas, nem a posição do ponteiro.

### Pedidos

| JSON | O que o gato faz |
|---|---|
| `{"kind":"say","text":"Oi"}` | balão com até 80 caracteres. `text` pode ter [uma versão por idioma](#textos-em-vários-idiomas) |
| `{"kind":"hearts"}` | solta corações |
| `{"kind":"wear","item":"laco"}` | veste um item da pasta `items` do mod |
| `{"kind":"take_off","item":"laco"}` | tira o item |
| `{"kind":"sleep"}` e `{"kind":"wake"}` | dorme ou acorda |
| `{"kind":"dance"}` e `{"kind":"stop_dancing"}` | balança a cabeça, com notinhas em volta (`api` 2) |

O item vestido por um mod cobre a escolha da pessoa sem apagá-la. Ele sai quando o mod é desligado
ou o app fecha. Se dois mods vestem o mesmo lugar, aparece o mais recente. Quando ele sai, volta o
anterior.

### Limites

- Sem rede e sem arquivos.
- 250 ms e 64 MB por aviso.
- Até 8 pedidos por resposta, com 4 KB no total.
- Se o mod falhar ou passar de um limite, o app o desliga e mostra o motivo.

## Exemplo em Rust

[`examples/mods/carinho`](../examples/mods/carinho): o carinho veste um laço, e ele sai depois de
um a dois minutos. O mod também inclui um teclado rosa. Ele não troca sozinho: escolha-o em "Teclado".

```sh
rustup target add wasm32-unknown-unknown
cd examples/mods/carinho
cargo build --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/carinho.wasm plugin.wasm
```

O `npm run tauri dev` e o `build` levam o exemplo compilado para dentro do app. Para testar em um MiAu
já instalado, compacte `mod.json`, `plugin.wasm` e `items/` em um `.zip` e use **Instalar mod…**.

## Curtindo um som

[`examples/mods/curtindo-um-som`](../examples/mods/curtindo-um-som) (Rust): o gato põe fones de
ouvido e balança a cabeça enquanto o mod está ligado. O MiAu não escuta o computador. A cor das conchas e a do arco se mudam em "Roupinhas e acessórios",
na linha "Cabeça". Os fones ocupam o lugar da cabeça e cobrem o gorro. Dormindo, o gato fica de fones e para de dançar. Compile
como o exemplo em Rust, trocando o nome da pasta. O arquivo gerado é `curtindo_um_som.wasm`.

## Exemplos em JavaScript e Python

- [`examples/mods/contador`](../examples/mods/contador) (JavaScript): a cada 100 teclas, o gato
  comemora.
- [`examples/mods/pausa`](../examples/mods/pausa) (Python): depois de 50 minutos com o gato
  acordado, ele pede uma pausa.

Para compilar os dois:

```sh
examples/mods/build-scripts.sh
```

O script funciona somente no Linux x86_64 com glibc 2.39 ou mais novo (Ubuntu 24.04, Debian 13). Ele baixa os compiladores do Extism
([js-pdk](https://github.com/extism/js-pdk) e [python-pdk](https://github.com/extism/python-pdk)) e o
[Binaryen](https://github.com/WebAssembly/binaryen) para a pasta `.tools/` do projeto. Ele não
instala nada no sistema.

**Atenção antes de distribuir um mod:** o compilador de Python copia as variáveis de ambiente de quem
compila para dentro do `plugin.wasm`, inclusive senhas e tokens. O script acima compila com o
ambiente vazio. Se você chamar o compilador direto, use `env -i`. Em Rust, o arquivo guarda o caminho
da sua pasta pessoal. Para evitar, compile com `RUSTFLAGS="--remap-path-prefix=$HOME=/build"`.

O `plugin.wasm` pronto funciona no Linux, no Windows e no macOS, e vai para dentro do app no próximo
`build`.

O compilador de JavaScript roda também no Windows e no macOS. O de Python não tem versão para Windows
e está na versão 0.1. Um mod em Python fica com cerca de 10 MB, um em JavaScript com 2,4 MB e um em
Rust com 120 KB.
