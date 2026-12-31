# Como criar roupinhas, acessórios, teclados e mouses

[English](items.en.md) · Português

Um item é uma pasta. O nome da pasta é o identificador: letras minúsculas, números e hífen.

```
meu-chapeu/
  item.json      nome, lugar no corpo e cores que a pessoa pode trocar
  awake.svg      desenho do gato acordado
  sleeping.svg   desenho do gato dormindo (opcional)
```

Copie a pasta para a pasta `items` do MiAu e reabra a janela de personalização. A janela mostra
o caminho dessa pasta e o motivo quando um item é recusado.

Os itens do app, em [`items/`](../items), usam este formato. Comece por um deles.

## item.json

```json
{
  "name": "Gorro",
  "slot": "head",
  "colors": [{ "key": "main", "label": "Gorro", "default": "#d94f4f" }]
}
```

- `slot`: `head`, `face`, `neck`, `body`, `keyboard` ou `mouse`. O gato usa um item em cada lugar.
- `name` e `label` podem ter [uma versão por idioma](mods.md#textos-em-vários-idiomas).
- `keyboard` e `mouse` substituem o desenho padrão. Eles usam somente `awake.svg`, porque são iguais
  com o gato dormindo. Para acender algo numa tecla ou num clique, dê a uma forma
  `class="light-left"` ou `class="light-right"`. As luzes do desenho padrão somem junto com ele.
- O teclado padrão ocupa `x=22 y=156`, com 154 × 36. O mouse padrão ocupa `x=194 y=158`, com 27 × 36.
- `colors`: opcional. O desenho lê cada cor como `var(--dye-chave)`, por exemplo
  `style="fill: var(--dye-main)"`.
- Um identificador já usado é recusado. Assim uma pasta não substitui um item do app.

## Desenhos

Desenhe no mesmo quadro do gato: `viewBox="0 0 240 200"`. Use
[`src/art/cat.svg`](../src/art/cat.svg) como guia embaixo da sua camada. Sem `sleeping.svg`, o
item não aparece enquanto o gato dorme.

O app aceita somente formas:

- Elementos: `g`, `path`, `circle`, `ellipse`, `rect`, `line`, `polyline`, `polygon`.
- Atributos: geometria, `transform`, `fill`, `stroke` e variações, `opacity`, `style`.
- `class="outline"` dá o mesmo contorno do gato. `light-left` e `light-right` são as luzes.

Script, estilo, imagem, texto, degradê ou link recusam o item inteiro. Converta texto em caminho.
Dentro de `style`, valem somente as propriedades de pintura (`fill`, `stroke`, `opacity`).
Metadados do editor, `id` e atributos desconhecidos são removidos. Cada arquivo tem até 64 KB.
