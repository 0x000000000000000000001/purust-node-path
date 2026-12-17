// POSIX path semantics for the supported Linux/macOS native profiles. The
// implementations mirror Node's `path.posix` so that behaviour matches the
// JavaScript FFI this package replaces.

pub const sep: &str = "/";
pub const delimiter: &str = ":";

pub struct ParsedPath {
    pub root: String,
    pub dir: String,
    pub base: String,
    pub ext: String,
    pub name: String,
}

pub fn isAbsolute(path: &str) -> bool {
    path.starts_with('/')
}

pub fn concat(segments: &[String]) -> String {
    join_posix(segments)
}

pub fn normalize(path: &str) -> String {
    normalize_posix(path)
}

pub fn dirname(path: &str) -> String {
    // The JS FFI normalizes the result of `path.dirname`.
    normalize_posix(&dirname_posix(path))
}

pub fn basename(path: &str) -> String {
    basename_posix(path)
}

pub fn basenameWithoutExt(path: &str, ext: &str) -> String {
    basename_without_ext(path, ext)
}

pub fn extname(path: &str) -> String {
    extname_posix(path)
}

pub fn relative(from: &str, to: &str) -> String {
    relative_posix(from, to)
}

pub fn resolve(segments: &[String], path: &str) -> String {
    // `path.resolve` reads the working directory; purust wraps this in a lazy Effect.
    resolve_posix(segments, path)
}

pub fn parse(path: &str) -> ParsedPath {
    parse_posix(path)
}

fn join_posix(segments: &[String]) -> String {
    let joined = segments
        .iter()
        .filter(|segment| !segment.is_empty())
        .cloned()
        .collect::<Vec<String>>()
        .join("/");
    if joined.is_empty() {
        return ".".to_owned();
    }
    normalize_posix(&joined)
}

fn normalize_string(path: &str, allow_above_root: bool) -> String {
    let mut segments: Vec<&str> = Vec::new();
    for segment in path.split('/') {
        match segment {
            "" | "." => {}
            ".." => match segments.last() {
                Some(last) if *last == ".." => {
                    if allow_above_root {
                        segments.push("..");
                    }
                }
                Some(_) => {
                    segments.pop();
                }
                None => {
                    if allow_above_root {
                        segments.push("..");
                    }
                }
            },
            _ => segments.push(segment),
        }
    }
    segments.join("/")
}

fn normalize_posix(path: &str) -> String {
    let absolute = path.starts_with('/');
    let trailing = path.ends_with('/');
    let normalized = normalize_string(path, !absolute);
    if normalized.is_empty() {
        if absolute {
            return "/".to_owned();
        }
        return if trailing { "./".to_owned() } else { ".".to_owned() };
    }
    let mut result = if absolute {
        format!("/{}", normalized)
    } else {
        normalized
    };
    if trailing {
        result.push('/');
    }
    result
}

fn dirname_posix(path: &str) -> String {
    if path.is_empty() {
        return ".".to_owned();
    }
    let absolute = path.starts_with('/');
    // Trailing separators are ignored, except for a lone root.
    let trimmed = if path.len() > 1 {
        path.trim_end_matches('/')
    } else {
        path
    };
    // The suffix is dropped before the last separator; the part before it is
    // the directory.
    match trimmed.rfind('/') {
        None => {
            if absolute {
                "/".to_owned()
            } else {
                ".".to_owned()
            }
        }
        Some(0) => "/".to_owned(),
        Some(index) => trimmed[..index].to_owned(),
    }
}

fn basename_posix(path: &str) -> String {
    let bytes = path.as_bytes();
    if bytes.is_empty() {
        return String::new();
    }
    let mut start = 0usize;
    let mut end: Option<usize> = None;
    let mut matched_slash = true;
    for i in (0..bytes.len()).rev() {
        if bytes[i] == b'/' {
            if !matched_slash {
                start = i + 1;
                break;
            }
        } else if end.is_none() {
            matched_slash = false;
            end = Some(i + 1);
        }
    }
    match end {
        None => String::new(),
        Some(end) => path[start..end].to_owned(),
    }
}

fn basename_without_ext(path: &str, ext: &str) -> String {
    let base = basename_posix(path);
    if ext.is_empty() || base.is_empty() {
        return base;
    }
    if base == ext {
        // `path.basename(p, ext)` only removes an extension that leaves a name.
        return if path == ext { String::new() } else { base };
    }
    if base.len() > ext.len() && base.ends_with(ext) {
        return base[..base.len() - ext.len()].to_owned();
    }
    base
}

fn extname_posix(path: &str) -> String {
    let bytes = path.as_bytes();
    let mut start_dot: Option<usize> = None;
    let mut start_part = 0usize;
    let mut end: Option<usize> = None;
    let mut matched_slash = true;
    let mut pre_dot_state = 0i32;
    for i in (0..bytes.len()).rev() {
        let code = bytes[i];
        if code == b'/' {
            if !matched_slash {
                start_part = i + 1;
                break;
            }
            continue;
        }
        if end.is_none() {
            matched_slash = false;
            end = Some(i + 1);
        }
        if code == b'.' {
            if start_dot.is_none() {
                start_dot = Some(i);
            } else if pre_dot_state != 1 {
                pre_dot_state = 1;
            }
        } else if start_dot.is_some() {
            pre_dot_state = -1;
        }
    }
    let (Some(start_dot), Some(end)) = (start_dot, end) else {
        return String::new();
    };
    // A lone leading dot or a `..` segment is not an extension.
    if pre_dot_state == 0
        || (pre_dot_state == 1 && start_dot + 1 == end && start_dot == start_part + 1)
    {
        return String::new();
    }
    path[start_dot..end].to_owned()
}

fn parse_posix(path: &str) -> ParsedPath {
    let mut parsed = ParsedPath {
        root: String::new(),
        dir: String::new(),
        base: String::new(),
        ext: String::new(),
        name: String::new(),
    };
    if path.is_empty() {
        return parsed;
    }
    let bytes = path.as_bytes();
    let absolute = bytes[0] == b'/';
    let start = if absolute {
        parsed.root = "/".to_owned();
        1
    } else {
        0
    };
    let mut start_dot: Option<usize> = None;
    let mut start_part = 0usize;
    let mut end: Option<usize> = None;
    let mut matched_slash = true;
    let mut pre_dot_state = 0i32;
    let mut i = bytes.len();
    while i > start {
        i -= 1;
        let code = bytes[i];
        if code == b'/' {
            if !matched_slash {
                start_part = i + 1;
                break;
            }
            continue;
        }
        if end.is_none() {
            matched_slash = false;
            end = Some(i + 1);
        }
        if code == b'.' {
            if start_dot.is_none() {
                start_dot = Some(i);
            } else if pre_dot_state != 1 {
                pre_dot_state = 1;
            }
        } else if start_dot.is_some() {
            pre_dot_state = -1;
        }
    }
    let strip_ext = match (start_dot, end) {
        (Some(start_dot), Some(end)) => {
            pre_dot_state == 0
                || (pre_dot_state == 1
                    && start_dot + 1 == end
                    && start_dot == start_part + 1)
        }
        _ => true,
    };
    if let Some(end) = end {
        if strip_ext {
            let base = path[start_part..end].to_owned();
            parsed.name = base.clone();
            parsed.base = base;
        } else {
            let start_dot = start_dot.expect("the extension start is known");
            parsed.name = path[start_part..start_dot].to_owned();
            parsed.base = path[start_part..end].to_owned();
            parsed.ext = path[start_dot..end].to_owned();
        }
    }
    if start_part > 0 {
        parsed.dir = path[..start_part - 1].to_owned();
    } else if absolute {
        parsed.dir = "/".to_owned();
    }
    parsed
}

fn resolve_posix(from: &[String], to: &str) -> String {
    let mut resolved = String::new();
    let mut absolute = false;
    {
        let mut consider = |path: &str| {
            if path.is_empty() || absolute {
                return;
            }
            resolved = if resolved.is_empty() {
                path.to_owned()
            } else {
                format!("{}/{}", path, resolved)
            };
            absolute = path.starts_with('/');
        };
        consider(to);
        for path in from.iter().rev() {
            consider(path);
        }
    }
    if !absolute {
        let cwd = std::env::current_dir()
            .map(|dir| dir.to_string_lossy().into_owned())
            .unwrap_or_default();
        resolved = if resolved.is_empty() {
            cwd
        } else {
            format!("{}/{}", cwd, resolved)
        };
    }
    normalize_posix(&resolved)
}

fn relative_posix(from: &str, to: &str) -> String {
    if from == to {
        return String::new();
    }
    let from_abs = resolve_posix(&[], from);
    let to_abs = resolve_posix(&[], to);
    if from_abs == to_abs {
        return String::new();
    }
    let from_parts: Vec<&str> = from_abs.split('/').collect();
    let to_parts: Vec<&str> = to_abs.split('/').collect();
    let mut common = 0usize;
    while common < from_parts.len()
        && common < to_parts.len()
        && from_parts[common] == to_parts[common]
    {
        common += 1;
    }
    let mut parts: Vec<String> = vec!["..".to_owned(); from_parts.len() - common];
    parts.extend(to_parts[common..].iter().map(|part| (*part).to_owned()));
    if parts.is_empty() {
        ".".to_owned()
    } else {
        parts.join("/")
    }
}
