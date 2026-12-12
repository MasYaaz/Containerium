use std::fmt::Display;

/// Detect and set the initial locale from the system environment.
pub fn init_locale() -> String {
    let locale = sys_locale::get_locale().unwrap_or_else(|| "en".to_owned());
    set_locale(&locale);
    locale
}

/// Set the active translation locale (normalizes e.g. `id-ID` -> `id`, `zh-CN` -> `zh_Hans`).
pub fn set_locale(locale: &str) {
    let normalized = locale.replace('-', "_");
    rust_i18n::set_locale(&normalized);
}

pub fn current_locale() -> String {
    rust_i18n::locale().to_string()
}

pub fn gettext(msgid: &str) -> String {
    apply_unicode_escapes(rust_i18n::t!(msgid).into_owned())
}

fn freplace(s: String, args: impl IntoIterator<Item = impl Display>) -> String {
    args.into_iter()
        .fold(s, |s, arg| s.replacen("{}", &arg.to_string(), 1))
}

pub fn gettext_f(format: &str, args: impl IntoIterator<Item = impl Display>) -> String {
    freplace(gettext(format), args)
}

pub fn ngettext(format: &str, format_plural: &str, n: u32) -> String {
    let template = if n == 1 {
        gettext(format)
    } else {
        gettext(format_plural)
    };
    freplace(template, [n])
}

pub fn ngettext_f(
    format: &str,
    format_plural: &str,
    n: u32,
    args: impl IntoIterator<Item = impl Display>,
) -> String {
    let template = if n == 1 {
        gettext(format)
    } else {
        gettext(format_plural)
    };
    freplace(template, args)
}

fn apply_unicode_escapes(s: String) -> String {
    if !s.contains(r"\u{") {
        return s;
    }

    let mut new = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\'
            && let Some((hex, rest)) = chars
                .as_str()
                .strip_prefix("u{")
                .and_then(|rest| rest.split_once('}'))
        {
            let Some(ch) = hex_to_char(hex) else {
                return s;
            };
            new.push(ch);
            chars = rest.chars();
        } else {
            new.push(c);
        }
    }

    new
}

fn hex_to_char(hex: &str) -> Option<char> {
    let u = u32::from_str_radix(hex, 16).ok()?;
    char::from_u32(u)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_apply_unicode_escapes() {
        assert_eq!(
            apply_unicode_escapes(r"abc \u{03a6} \u{2764} d".to_owned()),
            "abc \u{03a6} \u{2764} d".to_owned()
        );
    }

    #[test]
    fn test_gettext_and_format() {
        set_locale("en");
        assert_eq!(gettext("Start"), "Start");
        assert_eq!(gettext_f("Container {}", ["web"]), "Container web");
    }
}
