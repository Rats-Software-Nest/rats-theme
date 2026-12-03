# rats-theme

Tema inicial rats Original com 26 cores, parser TOML, validação e integração com `Style` do Ratatui. As outras seis famílias têm prévias de interface opt-in. As variantes oficiais estão pendentes de aprovação.

## Desenvolvimento

Requer Rust 1.92 ou posterior. Em um checkout integrado, mantenha os repositórios irmãos no mesmo diretório.

```sh
cargo test --locked
cargo doc --locked --no-deps
```

## Referências das prévias

As prévias usam cinco valores HEX por família a partir do acervo visual rats. O código de tema e os arquivos de distribuição dos projetos de origem ficaram fora do crate.

- [Dracula OSS](https://github.com/dracula/dracula-theme#color-palette-oss) (MIT).
- [Gruvbox](https://github.com/morhetz/gruvbox) (MIT/X11).
- [Everforest](https://github.com/sainnhe/everforest/blob/master/palette.md) (MIT).
- [Catppuccin](https://github.com/catppuccin/palette) (MIT).
- [Nightfox](https://github.com/EdenEast/nightfox.nvim) (MIT).
- [Material Theme, referência de cores](https://material-theme.com/docs/reference/color-palette/).
