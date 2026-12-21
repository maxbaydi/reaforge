//! Строки и токены: комментарии `;`, переносы `\`, кавычки, скобки.

/// Токен. `quoted` отличает пустой аргумент `''` от отсутствующего.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Token {
    pub text: String,
    pub quoted: bool,
}

impl Token {
    pub fn bare(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            quoted: false,
        }
    }
}

/// Логическая строка: склеенная из переносов, с номером первой исходной строки.
#[derive(Clone, Debug)]
pub(crate) struct Line {
    pub number: usize,
    pub tokens: Vec<Token>,
}

impl Line {
    /// Команда строки в нижнем регистре: WALTER не различает регистр команд.
    pub fn command(&self) -> String {
        self.tokens
            .first()
            .map(|token| token.text.to_ascii_lowercase())
            .unwrap_or_default()
    }

    pub fn args(&self) -> &[Token] {
        self.tokens.get(1..).unwrap_or_default()
    }
}

pub(crate) fn lines(source: &str) -> Vec<Line> {
    let mut result = Vec::new();
    let mut pending: Option<Line> = None;
    for (index, raw) in source.lines().enumerate() {
        let (mut tokens, continues) = tokenize(raw);
        let line = pending.get_or_insert_with(|| Line {
            number: index + 1,
            tokens: Vec::new(),
        });
        line.tokens.append(&mut tokens);
        if !continues {
            result.extend(pending.take().filter(|line| !line.tokens.is_empty()));
        }
    }
    result.extend(pending.filter(|line| !line.tokens.is_empty()));
    result
}

/// Токены строки и признак переноса на следующую.
fn tokenize(raw: &str) -> (Vec<Token>, bool) {
    let mut tokens = Vec::new();
    let mut word = String::new();
    let mut quote = None;
    for c in raw.chars() {
        if let Some(open) = quote {
            if c == open {
                tokens.push(Token {
                    text: std::mem::take(&mut word),
                    quoted: true,
                });
                quote = None;
            } else {
                word.push(c);
            }
            continue;
        }
        match c {
            ';' => break,
            '\'' | '"' => {
                flush(&mut word, &mut tokens);
                quote = Some(c);
            }
            '[' | ']' => {
                flush(&mut word, &mut tokens);
                tokens.push(Token::bare(c));
            }
            c if c.is_whitespace() => flush(&mut word, &mut tokens),
            c => word.push(c),
        }
    }
    flush(&mut word, &mut tokens);

    let continues = match tokens.last_mut() {
        Some(last) if !last.quoted && last.text.ends_with('\\') => {
            last.text.pop();
            true
        }
        _ => false,
    };
    tokens.retain(|token| token.quoted || !token.text.is_empty());
    (tokens, continues)
}

fn flush(word: &mut String, tokens: &mut Vec<Token>) {
    if !word.is_empty() {
        tokens.push(Token::bare(std::mem::take(word)));
    }
}
