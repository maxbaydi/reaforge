//! Рисунок, который хранится внутри проекта.

use std::sync::Arc;

use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use serde::{Deserialize, Serialize};

const PNG_PREFIX: &str = "data:image/png;base64,";

/// SVG или PNG. В файле проекта SVG записан текстом, PNG — строкой `data:`.
/// Копия ничего не стоит: содержимое общее.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct File(Arc<Content>);

#[derive(Debug, PartialEq, Eq)]
enum Content {
    Svg(String),
    Png(Vec<u8>),
}

#[derive(Debug, thiserror::Error)]
#[error("рисунок в проекте повреждён: {0}")]
pub struct ParseFileError(#[from] base64::DecodeError);

impl File {
    /// SVG — это текст, PNG — нет: по этому они и различаются.
    pub fn new(bytes: Vec<u8>) -> Self {
        let content = match String::from_utf8(bytes) {
            Ok(text) => Content::Svg(text),
            Err(error) => Content::Png(error.into_bytes()),
        };
        Self(Arc::new(content))
    }

    pub fn svg(&self) -> Option<&str> {
        match self.0.as_ref() {
            Content::Svg(text) => Some(text),
            Content::Png(_) => None,
        }
    }

    pub fn bytes(&self) -> &[u8] {
        match self.0.as_ref() {
            Content::Svg(text) => text.as_bytes(),
            Content::Png(bytes) => bytes,
        }
    }
}

/// Файл шрифта. В файле проекта — строка base64. Копия ничего не стоит.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct FontFile(Arc<Vec<u8>>);

impl FontFile {
    pub fn new(bytes: Vec<u8>) -> Self {
        Self(Arc::new(bytes))
    }

    pub fn bytes(&self) -> &[u8] {
        &self.0
    }

    /// Содержимое в том виде, в каком оно записано в проекте.
    pub fn encoded(&self) -> String {
        BASE64_STANDARD.encode(self.bytes())
    }
}

#[derive(Debug, thiserror::Error)]
#[error("шрифт в проекте повреждён: {0}")]
pub struct ParseFontError(#[from] base64::DecodeError);

impl TryFrom<String> for FontFile {
    type Error = ParseFontError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        Ok(Self::new(BASE64_STANDARD.decode(text)?))
    }
}

impl From<FontFile> for String {
    fn from(file: FontFile) -> Self {
        file.encoded()
    }
}

impl TryFrom<String> for File {
    type Error = ParseFileError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        let content = match text.strip_prefix(PNG_PREFIX) {
            Some(data) => Content::Png(BASE64_STANDARD.decode(data)?),
            None => Content::Svg(text),
        };
        Ok(Self(Arc::new(content)))
    }
}

impl From<File> for String {
    fn from(file: File) -> Self {
        match file.0.as_ref() {
            Content::Svg(text) => text.clone(),
            Content::Png(bytes) => format!("{PNG_PREFIX}{}", BASE64_STANDARD.encode(bytes)),
        }
    }
}
