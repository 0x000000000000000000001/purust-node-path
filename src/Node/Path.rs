// POSIX path.join semantics for the supported Linux/macOS native profiles.
// Work on the runtime string directly: only '/' and '.' are structural, so
// encoded UTF-16 code units (including lone surrogates) remain unchanged.
pub fn Node_Path_concat(segments: crate::UnknownType) -> crate::UnknownType {
    let mut joined = String::new();
    for segment in segments.unwrap_array().iter() {
        let segment = segment.unwrap_string();
        if !segment.is_empty() {
            if !joined.is_empty() { joined.push('/'); }
            joined.push_str(&segment);
        }
    }
    crate::Value::String(join_posix_path(&joined))
}

fn join_posix_path(path: &str) -> String {
    if path.is_empty() { return ".".into(); }
    let absolute = path.starts_with('/');
    let trailing_separator = path.ends_with('/');
    let mut segments = Vec::new();
    for segment in path.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                if segments.last().is_some_and(|last| *last != "..") {
                    segments.pop();
                } else if !absolute {
                    segments.push("..");
                }
            }
            _ => segments.push(segment),
        }
    }
    let mut result = segments.join("/");
    if absolute { result.insert(0, '/'); }
    if result.is_empty() { result.push('.'); }
    if trailing_separator && !result.ends_with('/') { result.push('/'); }
    result
}
