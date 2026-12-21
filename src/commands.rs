#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SkinCommand {
    Set(String),
    Own,
    Clear,
    Url(String),
}

/// Parses the literal path and named arguments of a `/skin ...` invocation.
pub fn parse(
    literals: &[String],
    arg: impl Fn(&str) -> Option<String>,
) -> Option<SkinCommand> {
    match literals {
        [root, sub] if root == "skin" => match sub.as_str() {
            "set" => arg("skin").map(SkinCommand::Set),
            "own" => Some(SkinCommand::Own),
            "clear" => Some(SkinCommand::Clear),
            "url" => arg("url").map(SkinCommand::Url),
            _ => None,
        },
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lits(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn parses_supported_subcommands() {
        assert_eq!(
            parse(&lits(&["skin", "set"]), |_| Some("Alex".into())),
            Some(SkinCommand::Set("Alex".into()))
        );
        assert_eq!(parse(&lits(&["skin", "own"]), |_| None), Some(SkinCommand::Own));
        assert_eq!(parse(&lits(&["skin", "clear"]), |_| None), Some(SkinCommand::Clear));
        assert_eq!(
            parse(&lits(&["skin", "url"]), |_| Some("https://example.com/a.png".into())),
            Some(SkinCommand::Url("https://example.com/a.png".into()))
        );
    }

    #[test]
    fn rejects_unknown_roots_subcommands_and_missing_arguments() {
        assert_eq!(parse(&lits(&["skinv"]), |_| None), None);
        assert_eq!(parse(&lits(&["skin", "foo"]), |_| None), None);
        assert_eq!(parse(&lits(&["skin", "set"]), |_| None), None);
        assert_eq!(parse(&lits(&["skin", "url"]), |_| None), None);
        assert_eq!(parse(&[], |_| None), None);
    }
}
