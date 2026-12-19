# Papéis cromáticos

`Theme::original()` e `Theme::default()` carregam o rats Original v1. A decisão de 17/12/2026, registrada em **Completar tema rats**, define 60 papéis em oito categorias, com 24 valores HEX distintos. O arquivo `rats-original-v1.toml` registra os identificadores e valores usados pela biblioteca.

| Categoria | Identificador | Papéis |
| --- | --- | ---: |
| Base | `base` | 10 |
| Papéis semânticos | `semantica` | 8 |
| Markdown | `markdown` | 7 |
| Sintaxe | `sintaxe` | 10 |
| Matizes | `matizes` | 9 |
| Interação | `interacao` | 6 |
| Git e diff | `git` | 6 |
| Diagnósticos | `diagnosticos` | 4 |

```rust
use rats_theme::Theme;

let theme = Theme::original();
let link = theme.role("markdown", "link");
let warning = theme.role("semantica", "aviso");
let diagnostic_warning = theme.role("diagnosticos", "aviso");
```

`Theme::role` retorna `Option<Color>`. Os nomes são sensíveis a maiúsculas e minúsculas. A categoria faz parte da consulta, pois `semantica.aviso` vale `#FE8019` e `diagnosticos.aviso` vale `#FABD2F`.

## Consultas existentes

`Theme::ui` e `Theme::syntax` usam o papel v1 correspondente quando há um mapeamento em `role_aliases`. Por exemplo, `ui("surface")` lê `base.superficie` e `syntax("comment")` lê `sintaxe.comentario`. As consultas de sintaxe `parameter`, `macro` e `module` continuam com as associações anteriores. `Theme::color` consulta a paleta nomeada definida em `rats-original.toml`, usada também pela extensão de tema.

## Configuração

`Theme::parse` aceita o formato TOML anterior, com `[theme]`, `[palette]`, `[ui]` e `[syntax]` opcional. Para expor novos papéis, adicione uma tabela como `[roles.markdown]` com valores HEX de seis dígitos. `[role_aliases.ui]` e `[role_aliases.syntax]` podem apontar para esses papéis com o formato `categoria.papel`. O parser rejeita cores inválidas e referências inexistentes.

As prévias e temas personalizados podem omitir papéis. Faça o tratamento de `None` ao consultar papéis em temas que o usuário pode trocar.
