# Why path_as_uri

A path printed in a terminal is clickable when it is written as a `file://` URI, and gluing `file://` in front of it
breaks on spaces and other special characters. `path_as_uri` turns an absolute path into that URI in one call.

## When not to use it

- You can depend on [`url`](https://github.com/servo/rust-url) directly. `Url::from_file_path` does the whole
  conversion, and this crate is a thin wrapper around it. A new project should start there:

  ```rust
  let uri = url::Url::from_file_path(path).map(String::from); // Err(()) for a relative path
  ```

- You also need the way back (`to_file_path`) or a directory URI with a trailing slash (`from_directory_path`).

## Compared with

Checked on 2026-12-31.

| Alternative                                                                                        | Best at                                                                                                    | Pick it instead when                                              |
| -------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------- |
| [`url::Url::from_file_path`](https://docs.rs/url/latest/url/struct.Url.html#method.from_file_path) | The conversion itself: percent-encoding, Windows drive and UNC paths, any `AsRef<Path>`; also the way back | Almost always. It needs no crate beyond `url`                     |
| [file_url](https://github.com/conda/rattler/tree/main/crates/file_url)                             | Unix and Windows paths and `file://` URLs handled the same on every system                                 | You process paths or URLs that come from another operating system |
| [percent-encoding](https://github.com/servo/rust-url/tree/main/percent_encoding)                   | Encoding with your own set of characters                                                                   | You build the string yourself and want no URL type                |

The nearest substitute by hand is `format!("file://{path}")`, which is right only for paths without characters that
need encoding.

What this crate adds to `url`: an error type that names the rejected path instead of `()`, a `String` result, and a
variant that panics. No existing user needs to move for correctness; nothing here is missing from `url` that a few
lines cannot do.

## What stays out

Three functions for absolute paths. Relative paths are not resolved, URIs are not parsed back, and no terminal
hyperlink escape codes are written.

## Sources

Searched on crates.io: file uri path; path to file url; file url. Read on 2026-12-31: the source of `url`
([`from_file_path`](https://github.com/servo/rust-url/blob/main/url/src/lib.rs)) and of
[file_url 0.3.3](https://crates.io/crates/file_url/0.3.3). Other crates may exist.
