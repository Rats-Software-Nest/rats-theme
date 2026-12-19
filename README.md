# rats-theme

Tema padrão rats Original v1 com 60 papéis cromáticos, parser TOML, validação e integração com `Style` do Ratatui. As outras seis famílias têm prévias de interface opt-in. As variantes oficiais estão pendentes de aprovação.

Use `Theme::original().role("markdown", "link")` para consultar os papéis oficiais. O contrato está em [rats-original-v1.toml](rats-original-v1.toml). O [guia de papéis cromáticos](docs/reference/roles.md) descreve as categorias e o uso das APIs existentes.

## Desenvolvimento

Requer Rust 1.92 ou posterior. Em um checkout integrado, mantenha os repositórios irmãos no mesmo diretório.

```sh
cargo test --locked --jobs 5
python3 -m pip install -r docs/requirements.txt
bash docs/build.sh target/docs
```

## Referências das prévias

As prévias usam cinco valores HEX por família a partir do acervo visual rats. O código de tema e os arquivos de distribuição dos projetos de origem ficaram fora do crate.

- [Dracula OSS](https://github.com/dracula/dracula-theme#color-palette-oss) (MIT).
- [Gruvbox](https://github.com/morhetz/gruvbox) (MIT/X11).
- [Everforest](https://github.com/sainnhe/everforest/blob/master/palette.md) (MIT).
- [Catppuccin](https://github.com/catppuccin/palette) (MIT).
- [Nightfox](https://github.com/EdenEast/nightfox.nvim) (MIT).
- [Material Theme, referência de cores](https://material-theme.com/docs/reference/color-palette/).
