//! Paletas, papéis semânticos e estilos Ratatui.

use ratatui::style::{Color, Style};
use serde::Deserialize;
use std::{collections::BTreeMap, io};

/// Famílias aprovadas, começando pelo tema ativo inicialmente.
pub const FAMILIES: [&str; 7] = [
    "rats-original",
    "dracula",
    "gruvbox",
    "everforest",
    "catppuccin",
    "nightfox",
    "material",
];

/// Definição oficial incorporada ao crate.
pub const ORIGINAL_TOML: &str = include_str!("../rats-original.toml");

/// Tema validado e pronto para uso.
#[derive(Debug, Deserialize)]
pub struct Theme {
    theme: Metadata,
    palette: BTreeMap<String, String>,
    ui: BTreeMap<String, String>,
    #[serde(default)]
    syntax: BTreeMap<String, String>,
}

#[derive(Debug, Deserialize)]
struct Metadata {
    id: String,
    name: String,
}

fn rgb(value: &str) -> Option<Color> {
    let bytes = value.as_bytes();
    if bytes.len() != 7 || bytes[0] != b'#' || !bytes[1..].iter().all(u8::is_ascii_hexdigit) {
        return None;
    }
    let number = u32::from_str_radix(&value[1..], 16).ok()?;
    Some(Color::Rgb(
        (number >> 16) as u8,
        (number >> 8) as u8,
        number as u8,
    ))
}

impl Theme {
    pub fn original() -> Self {
        Self::parse(ORIGINAL_TOML).expect("paleta oficial incorporada válida")
    }

    pub fn parse(source: &str) -> io::Result<Self> {
        let theme: Self = toml::from_str(source)
            .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
        let invalid = |message: String| io::Error::new(io::ErrorKind::InvalidData, message);
        if theme.id().trim().is_empty() || theme.name().trim().is_empty() {
            return Err(invalid("tema sem identificador ou nome".into()));
        }
        for (name, value) in &theme.palette {
            if rgb(value).is_none() {
                return Err(invalid(format!("cor inválida: {name}")));
            }
        }
        for name in theme.ui.values().chain(theme.syntax.values()) {
            if !theme.palette.contains_key(name) {
                return Err(invalid(format!("cor desconhecida: {name}")));
            }
        }
        if theme.ui("background").is_none() || theme.ui("foreground").is_none() {
            return Err(invalid("tema sem fundo ou texto principal".into()));
        }
        Ok(theme)
    }

    pub fn id(&self) -> &str {
        &self.theme.id
    }
    pub fn name(&self) -> &str {
        &self.theme.name
    }
    pub fn color(&self, name: &str) -> Option<Color> {
        rgb(self.palette.get(name)?)
    }
    pub fn ui(&self, role: &str) -> Option<Color> {
        self.color(self.ui.get(role)?)
    }
    pub fn syntax(&self, role: &str) -> Option<Color> {
        self.color(self.syntax.get(role)?)
    }
    pub fn base_style(&self) -> Style {
        Style::default()
            .fg(self.ui("foreground").unwrap())
            .bg(self.ui("background").unwrap())
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self::original()
    }
}

/// Prévia mínima de uma família externa, com as cinco cores de interface do
/// acervo visual. As prévias são opt-in e não definem a variante oficial.
pub fn preview(family: &str) -> Option<Theme> {
    let (name, colors) = match family {
        "dracula" => (
            "Dracula",
            ["#282A36", "#F8F8F2", "#8BE9FD", "#FF79C6", "#BD93F9"],
        ),
        "gruvbox" => (
            "Gruvbox",
            ["#282828", "#EBDBB2", "#B8BB26", "#FABD2F", "#FE8019"],
        ),
        "everforest" => (
            "Everforest",
            ["#2D353B", "#D3C6AA", "#A7C080", "#DBBC7F", "#E69875"],
        ),
        "catppuccin" => (
            "Catppuccin",
            ["#1E1E2E", "#CDD6F4", "#A6E3A1", "#FAB387", "#CBA6F7"],
        ),
        "nightfox" => (
            "Nightfox",
            ["#192330", "#CDCECF", "#63CDCF", "#DBC074", "#F4A261"],
        ),
        "material" => (
            "Material",
            ["#263238", "#EEFFFF", "#80CBC4", "#FFCB6B", "#82AAFF"],
        ),
        _ => return None,
    };
    let roles = [
        "background",
        "foreground",
        "primary_action",
        "focus",
        "brand_accent",
    ];
    let palette = roles
        .into_iter()
        .zip(colors)
        .map(|(role, color)| (role.into(), color.into()))
        .collect();
    let ui = roles
        .into_iter()
        .map(|role| (role.into(), role.into()))
        .collect();
    Some(Theme {
        theme: Metadata {
            id: format!("{family}-preview"),
            name: name.into(),
        },
        palette,
        ui,
        syntax: BTreeMap::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_external_families_have_distinct_opt_in_previews() {
        assert!(preview("rats-original").is_none());
        for family in &FAMILIES[1..] {
            let theme = preview(family).unwrap();
            assert_eq!(theme.id(), format!("{family}-preview"));
            assert!(theme.ui("foreground").is_some());
            assert!(theme.ui("focus").is_some());
        }
    }

    #[test]
    fn preserves_the_official_palette() {
        let theme = Theme::default();
        assert_eq!(theme.id(), "rats-original");
        assert_eq!(theme.palette.len(), 26);
        for (name, value) in [
            ("charcoal", "#28211C"),
            ("cream", "#EBDBB2"),
            ("olive", "#98971A"),
            ("mustard", "#D79921"),
            ("rust", "#CC4D22"),
        ] {
            assert_eq!(theme.palette[name], value);
        }
        assert_eq!(theme.syntax("comment"), theme.color("muted"));
    }

    #[test]
    fn rejects_a_dangling_color_reference() {
        assert!(
            Theme::parse(&ORIGINAL_TOML.replace("comment = \"muted\"", "comment = \"missing\""))
                .is_err()
        );
    }
}
