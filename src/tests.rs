use super::*;
use proptest::prelude::*;
use std::panic;

// Absolute and relative paths differ per platform: a Unix path has no drive on Windows.
#[cfg(unix)]
mod platform {
    pub const ABSOLUTE: &str = "/path/to/file.txt";
    pub const ABSOLUTE_URI: &str = "file:///path/to/file.txt";
    pub const WITH_SPACES: &str = "/path/to/file with spaces.txt";
    pub const WITH_SPACES_URI: &str = "file:///path/to/file%20with%20spaces.txt";
    pub const WITH_SPECIAL: &str = "/tmp/a#b?c%d.txt";
    pub const WITH_SPECIAL_URI: &str = "file:///tmp/a%23b%3Fc%25d.txt";
    pub const WITH_UNICODE: &str = "/tmp/файл ü.txt";
    pub const WITH_UNICODE_URI: &str = "file:///tmp/%D1%84%D0%B0%D0%B9%D0%BB%20%C3%BC.txt";
    pub const ROOT: &str = "/";
    pub const ROOT_URI: &str = "file:///";
    /// The prefix of every generated absolute path.
    pub const PREFIX: &str = "/";
    /// A Unix file name: any character but the separator `/` and NUL.
    pub const SEGMENT: &str = "[^/\\x00]{1,12}";
}

#[cfg(windows)]
mod platform {
    pub const ABSOLUTE: &str = r"C:\path\to\file.txt";
    pub const ABSOLUTE_URI: &str = "file:///C:/path/to/file.txt";
    pub const WITH_SPACES: &str = r"C:\path\to\file with spaces.txt";
    pub const WITH_SPACES_URI: &str = "file:///C:/path/to/file%20with%20spaces.txt";
    pub const WITH_SPECIAL: &str = r"C:\tmp\a#b%d.txt";
    pub const WITH_SPECIAL_URI: &str = "file:///C:/tmp/a%23b%25d.txt";
    pub const WITH_UNICODE: &str = r"C:\tmp\файл ü.txt";
    pub const WITH_UNICODE_URI: &str = "file:///C:/tmp/%D1%84%D0%B0%D0%B9%D0%BB%20%C3%BC.txt";
    pub const ROOT: &str = r"C:\";
    pub const ROOT_URI: &str = "file:///C:/";
    /// The prefix of every generated absolute path.
    pub const PREFIX: &str = r"C:\";
    /// Windows forbids `<>:"/\|?*` and control characters in a file name.
    pub const SEGMENT: &str = "[^<>:\"/\\\\|?*\\x00-\\x1f]{1,12}";
}

const RELATIVE: &str = "./invalid/path/to/file.txt";

#[test]
fn path_as_uri() {
    let uri = get_path_as_uri_or_error(Path::new(platform::ABSOLUTE)).unwrap();
    assert_eq!(uri.as_str(), platform::ABSOLUTE_URI);
}

#[test]
fn path_as_uri_as_string() {
    let uri_string = get_path_as_uri_string_or_error(Path::new(platform::ABSOLUTE)).unwrap();
    assert_eq!(uri_string, platform::ABSOLUTE_URI);
}

#[test]
fn path_as_uri_rejects_relative() {
    let result = get_path_as_uri_or_error(Path::new(RELATIVE));
    assert!(matches!(result, Err(PathAsUriError::NotAbsolute { .. })));
}

#[test]
fn path_as_uri_rejects_empty() {
    let result = get_path_as_uri_string_or_error(Path::new(""));
    assert!(
        matches!(result, Err(PathAsUriError::NotAbsolute { path }) if path.as_os_str().is_empty())
    );
}

#[test]
fn error_message_contains_the_path() {
    let error = get_path_as_uri_or_error(Path::new(RELATIVE)).unwrap_err();
    assert!(
        matches!(&error, PathAsUriError::NotAbsolute { path } if path == Path::new(RELATIVE)),
        "{error:?}"
    );
    assert!(error.to_string().contains(RELATIVE), "{error}");
}

#[test]
fn path_as_uri_string() {
    let uri_string = get_path_as_uri_string(Path::new(platform::ABSOLUTE));
    assert_eq!(uri_string, platform::ABSOLUTE_URI);
}

#[test]
fn path_as_uri_string_panics_on_relative() {
    let result = panic::catch_unwind(|| get_path_as_uri_string(Path::new(RELATIVE)));
    result.unwrap_err();
}

#[test]
fn path_as_uri_string_whitespace() {
    let uri_string = get_path_as_uri_string(Path::new(platform::WITH_SPACES));
    assert_eq!(uri_string, platform::WITH_SPACES_URI);
}

#[test]
fn reserved_uri_characters_are_percent_encoded() {
    let uri_string = get_path_as_uri_string(Path::new(platform::WITH_SPECIAL));
    assert_eq!(uri_string, platform::WITH_SPECIAL_URI);
}

#[test]
fn non_ascii_is_percent_encoded_as_utf8() {
    let uri_string = get_path_as_uri_string(Path::new(platform::WITH_UNICODE));
    assert_eq!(uri_string, platform::WITH_UNICODE_URI);
}

#[test]
fn root_folder() {
    let uri_string = get_path_as_uri_string(Path::new(platform::ROOT));
    assert_eq!(uri_string, platform::ROOT_URI);
}

#[cfg(windows)]
#[test]
fn windows_unc_path_puts_the_server_in_the_host() {
    let uri_string = get_path_as_uri_string(Path::new(r"\\server\share\file.txt"));
    assert_eq!(uri_string, "file://server/share/file.txt");
}

#[cfg(windows)]
#[test]
fn windows_path_without_drive_is_rejected() {
    // Rooted but not absolute on Windows: it has no drive or UNC prefix.
    let error = get_path_as_uri_or_error(Path::new(r"\path\to\file.txt")).unwrap_err();
    assert!(error.to_string().contains(r"\path\to\file.txt"), "{error}");
}

#[cfg(windows)]
#[test]
fn windows_device_namespace_path_is_rejected() {
    // A device-namespace prefix is neither a disk nor a UNC prefix.
    let error = get_path_as_uri_or_error(Path::new(r"\\.\COM42")).unwrap_err();
    assert!(error.to_string().contains(r"\\.\COM42"), "{error}");
    let result = panic::catch_unwind(|| get_path_as_uri_string(Path::new(r"\\.\COM42")));
    result.unwrap_err();
}

#[cfg(windows)]
#[test]
fn windows_long_path_over_260_chars_is_converted() {
    // Url::from_file_path has no 260-character MAX_PATH limit.
    let name = "a".repeat(300);
    let path = format!(r"C:\{name}");
    let uri_string = get_path_as_uri_string(Path::new(&path));
    assert_eq!(uri_string, format!("file:///C:/{name}"));
}

/// A file or folder name: no separator, never `.` or `..` (those are not stored as path segments).
fn segment() -> impl Strategy<Value = String> {
    proptest::string::string_regex(platform::SEGMENT)
        .unwrap()
        .prop_filter("not a dot segment", |name| name != "." && name != "..")
}

/// An absolute path of one to five segments.
fn absolute_path() -> impl Strategy<Value = PathBuf> {
    proptest::collection::vec(segment(), 1..=5).prop_map(|segments| {
        let mut path = PathBuf::from(platform::PREFIX);
        path.extend(segments);
        path
    })
}

/// A relative path of one to five segments.
fn relative_path() -> impl Strategy<Value = PathBuf> {
    proptest::collection::vec(segment(), 1..=5)
        .prop_map(|segments| segments.into_iter().collect::<PathBuf>())
        // A generated first segment like `C:` would make a drive-relative path on Windows; still not absolute.
        .prop_filter("relative", |path| path.is_relative())
}

proptest! {
    /// The URI string parses back to the same path: what a terminal opens is the file that was given.
    #[test]
    fn absolute_path_round_trips_through_the_uri_string(path in absolute_path()) {
        let uri_string = get_path_as_uri_string_or_error(&path).unwrap();
        let parsed = Url::parse(&uri_string).unwrap();
        prop_assert_eq!(parsed.to_file_path().unwrap(), path);
    }

    /// The string is a well-formed, clickable `file://` URI: no raw whitespace, no fragment or query.
    #[test]
    fn uri_string_is_a_clean_file_uri(path in absolute_path()) {
        let uri = get_path_as_uri_or_error(&path).unwrap();
        prop_assert_eq!(uri.scheme(), "file");
        prop_assert!(uri.fragment().is_none());
        prop_assert!(uri.query().is_none());
        prop_assert!(!uri.as_str().chars().any(char::is_whitespace), "{}", uri);
    }

    /// The three functions agree with each other.
    #[test]
    fn the_three_functions_agree(path in absolute_path()) {
        let uri = get_path_as_uri_or_error(&path).unwrap();
        let uri_string = get_path_as_uri_string_or_error(&path).unwrap();
        prop_assert_eq!(uri.as_str(), uri_string.as_str());
        prop_assert_eq!(get_path_as_uri_string(&path), uri_string);
    }

    /// A relative path is never converted, and the error names it.
    #[test]
    fn relative_path_is_an_error_naming_the_path(path in relative_path()) {
        let error = get_path_as_uri_string_or_error(&path).unwrap_err();
        let PathAsUriError::NotAbsolute { path: in_error } = &error;
        prop_assert_eq!(in_error, &path);
        prop_assert!(error.to_string().contains(&path.display().to_string()));
    }
}
