# Como criar roupinhas e acessórios

Um item é uma pasta. O nome da pasta é o identificador: letras minúsculas, números e hífen.

```
meu-chapeu/
  item.json      nome, lugar no corpo e cores que a pessoa pode trocar
  awake.svg      desenho do gato acordado
  sleeping.svg   desenho do gato dormindo (opcional)
```

Copie a pasta para a pasta `items` do Miau e reabra a janela de personalização. A janela mostra
o caminho dessa pasta e o motivo quando um item é recusado.

Os quatro itens do app, em [`items/`](../items), usam este formato. Comece por um deles.

## item.json

```json
{
  "name": "Gorro",
  "slot": "head",
  "colors": [{ "key": "main", "label": "Gorro", "default": "#d94f4f" }]
}
```

- `slot`: `head`, `face`, `neck` ou `body`. O gato usa um item em cada lugar.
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
- `class="outline"` dá o mesmo contorno do gato.

Script, estilo, imagem, texto, degradê ou link recusam o item inteiro. Converta texto em caminho.
Dentro de `style`, valem somente as propriedades de pintura (`fill`, `stroke`, `opacity`).
Metadados do editor, `id` e atributos desconhecidos são removidos. Cada arquivo tem até 64 KB.
