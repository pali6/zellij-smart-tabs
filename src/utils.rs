use std::collections::HashSet;

pub fn short_path(path: &str) -> String {
    path.rsplit('/')
        .find(|s| !s.is_empty())
        .unwrap_or(path)
        .to_string()
}

pub fn parse_git_root(stdout: &[u8]) -> Option<String> {
    let root = String::from_utf8_lossy(stdout).trim().to_string();
    if root.is_empty() { None } else { Some(root) }
}

/// Returns (program, args) for the given argv.
///
/// program is the basename of the first token whose basename is not in
/// skip. args is every token following the program, verbatim.
pub fn extract_program_and_args(
    cmd: &[&str],
    skip: &HashSet<String>,
) -> (Option<String>, Vec<String>) {
    let mut program: Option<String> = None;
    let mut args: Vec<String> = Vec::new();
    for token in cmd {
        if program.is_none() {
            let basename = token.rsplit('/').next().unwrap_or(token);
            if basename.is_empty() {
                continue;
            }
            if skip.contains(basename) {
                continue;
            }
            program = Some(basename.to_string());
        } else {
            args.push((*token).to_string());
        }
    }
    (program, args)
}

pub fn tilde_path(path: &str, home: &str) -> String {
    if home.is_empty() {
        return path.to_string();
    }
    let home = home.trim_end_matches('/');
    let prefix = format!("{home}/");
    if let Some(rest) = path.strip_prefix(&prefix) {
        if rest.is_empty() {
            return "~".to_string();
        }
        return format!("~/{rest}");
    }
    if path == home {
        return "~".to_string();
    }
    path.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_short_path() {
        assert_eq!(short_path("/home/user/Projects/my-project"), "my-project");
        assert_eq!(short_path("/home/user/Projects/my-project/"), "my-project");
        assert_eq!(short_path("/"), "/");
        assert_eq!(short_path("~"), "~");
    }

    #[test]
    fn test_parse_git_root() {
        assert_eq!(parse_git_root(b"/home/user/project\n"), Some("/home/user/project".into()));
        assert_eq!(parse_git_root(b""), None);
    }

    #[test]
    fn test_extract_program_and_args() {
        let no_skip = HashSet::new();
        assert_eq!(
            extract_program_and_args(&["nvim", "src/main.rs"], &no_skip),
            (Some("nvim".into()), vec!["src/main.rs".to_string()]),
        );
        assert_eq!(
            extract_program_and_args(&["/usr/bin/nvim"], &no_skip),
            (Some("nvim".into()), Vec::<String>::new()),
        );
        assert_eq!(
            extract_program_and_args(&["cargo", "build", "--release"], &no_skip),
            (
                Some("cargo".into()),
                vec!["build".to_string(), "--release".to_string()],
            ),
        );
        assert_eq!(
            extract_program_and_args(&[], &no_skip),
            (None, Vec::<String>::new()),
        );
    }

    #[test]
    fn test_extract_program_and_args_skips_wrappers() {
        let skip: HashSet<String> = ["sudo".to_string()].into();
        assert_eq!(
            extract_program_and_args(&["sudo", "nvim", "file.rs"], &skip),
            (Some("nvim".into()), vec!["file.rs".to_string()]),
        );
        assert_eq!(
            extract_program_and_args(&["/usr/bin/sudo", "/usr/bin/nvim"], &skip),
            (Some("nvim".into()), Vec::<String>::new()),
        );
        assert_eq!(
            extract_program_and_args(&["sudo"], &skip),
            (None, Vec::<String>::new()),
        );
    }

    #[test]
    fn test_tilde_path() {
        let cases = vec![
            ("/home/user", "/home/user", "~"),
            ("/home/user/", "/home/user", "~"),
            ("/home/user/Projects/foo", "/home/user", "~/Projects/foo"),
            ("/etc/config", "/home/user", "/etc/config"),
            ("/home/user", "", "/home/user"),
            ("/home/username/foo", "/home/user", "/home/username/foo"),
            ("/home/user", "/home/user/", "~"),
            ("/home/user/foo", "/home/user/", "~/foo"),
        ];
        for (path, home, expected) in cases {
            assert_eq!(
                tilde_path(path, home),
                expected,
                "tilde_path({:?}, {:?})",
                path,
                home
            );
        }
    }
}
