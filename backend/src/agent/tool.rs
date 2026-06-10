use std::path::{Path, PathBuf};

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct FileChange {
    pub path: String,
    pub status: FileChangeStatus,
    pub diff: String,
    pub language: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FileChangeStatus {
    Added,
    Modified,
    Removed,
}

use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct ToolCall {
    #[serde(rename = "tool")]
    action: String,
    path: Option<String>,
    content: Option<String>,
}

fn detect_language(path: &str) -> &str {
    match std::path::Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
    {
        "rs" => "rust",
        "ts" | "tsx" => "typescript",
        "js" | "jsx" => "javascript",
        "vue" => "vue",
        "py" => "python",
        "go" => "go",
        "java" => "java",
        "css" => "css",
        "html" => "html",
        "json" => "json",
        "toml" => "toml",
        "yaml" | "yml" => "yaml",
        "md" => "markdown",
        "sql" => "sql",
        "sh" | "bash" => "bash",
        ext => ext,
    }
}

fn resolve_path(work_dir: &Path, relative: &str) -> Option<PathBuf> {
    if relative.contains("..") || relative.starts_with('/') {
        return None;
    }
    Some(work_dir.join(relative))
}

fn compute_diff(old: &str, new: &str) -> String {
    let diff = similar::TextDiff::from_lines(old, new);
    let mut buf = String::new();
    for op in diff.ops() {
        let iter = diff.iter_changes(op);
        for change in iter {
            let prefix = match change.tag() {
                similar::ChangeTag::Equal => " ",
                similar::ChangeTag::Insert => "+",
                similar::ChangeTag::Delete => "-",
            };
            buf.push_str(prefix);
            buf.push_str(change.value());
        }
    }
    buf
}

pub fn execute_tools(response: &str, work_dir: &Path) -> Vec<FileChange> {
    let mut changes = Vec::new();

    for line in response.lines() {
        let trimmed = line.trim();
        let call: ToolCall = match serde_json::from_str(trimmed) {
            Ok(c) => c,
            Err(_) => continue,
        };

        match call.action.as_str() {
            "write_file" => {
                let Some(path) = &call.path else { continue };
                let Some(content) = &call.content else { continue };

                let Some(full_path) = resolve_path(work_dir, path) else {
                    continue;
                };

                let language = detect_language(path).to_string();

                let old_content = std::fs::read_to_string(&full_path).unwrap_or_default();

                let parent = full_path.parent();
                if let Some(dir) = parent {
                    if !dir.exists() {
                        let _ = std::fs::create_dir_all(dir);
                    }
                }

                match std::fs::write(&full_path, content) {
                    Ok(_) => {
                        let diff = compute_diff(&old_content, content);
                        let status = if old_content.is_empty() {
                            FileChangeStatus::Added
                        } else {
                            FileChangeStatus::Modified
                        };
                        changes.push(FileChange {
                            path: path.clone(),
                            status,
                            diff,
                            language,
                        });
                    }
                    Err(e) => {
                        changes.push(FileChange {
                            path: path.clone(),
                            status: FileChangeStatus::Modified,
                            diff: format!("Error writing file: {e}"),
                            language,
                        });
                    }
                }
            }
            "delete_file" => {
                let Some(path) = &call.path else { continue };

                let Some(full_path) = resolve_path(work_dir, path) else {
                    continue;
                };

                let language = detect_language(path).to_string();

                match std::fs::read_to_string(&full_path) {
                    Ok(old_content) => {
                        let diff = compute_diff(&old_content, "");
                        let _ = std::fs::remove_file(&full_path);
                        changes.push(FileChange {
                            path: path.clone(),
                            status: FileChangeStatus::Removed,
                            diff,
                            language,
                        });
                    }
                    Err(_) => {
                        changes.push(FileChange {
                            path: path.clone(),
                            status: FileChangeStatus::Removed,
                            diff: format!("File not found: {path}"),
                            language,
                        });
                    }
                }
            }
            _ => {}
        }
    }

    changes
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_detect_language() {
        assert_eq!(detect_language("main.rs"), "rust");
        assert_eq!(detect_language("app.ts"), "typescript");
        assert_eq!(detect_language("index.vue"), "vue");
        assert_eq!(detect_language("style.css"), "css");
        assert_eq!(detect_language("unknown.xyz"), "xyz");
    }

    #[test]
    fn test_resolve_path_rejects_traversal() {
        let work_dir = Path::new("/tmp/test-work");
        assert!(resolve_path(work_dir, "../etc/passwd").is_none());
        assert!(resolve_path(work_dir, "/etc/passwd").is_none());
        assert!(resolve_path(work_dir, "foo/../../bar").is_none());
    }

    #[test]
    fn test_resolve_path_allows_normal() {
        let work_dir = Path::new("/tmp/test-work");
        assert!(resolve_path(work_dir, "src/main.rs").is_some());
        assert!(resolve_path(work_dir, "a/b/c.txt").is_some());
    }

    #[test]
    fn test_compute_diff() {
        let diff = compute_diff("old line\n", "new line\n");
        assert!(diff.contains("-"));
        assert!(diff.contains("+"));
        assert!(diff.contains("old"));
        assert!(diff.contains("new"));
    }

    #[test]
    fn test_execute_tools_write_new_file() {
        let tmp = std::env::temp_dir().join("bincode_test_write_new");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        let response = r#"{"tool": "write_file", "path": "hello.txt", "content": "Hello, World!\n"}"#;
        let changes = execute_tools(response, &tmp);

        assert_eq!(changes.len(), 1);
        assert!(matches!(changes[0].status, FileChangeStatus::Added));
        assert_eq!(changes[0].path, "hello.txt");
        assert!(changes[0].diff.contains("+"));
        assert!(fs::read_to_string(tmp.join("hello.txt")).unwrap().contains("Hello"));

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_execute_tools_overwrite_file() {
        let tmp = std::env::temp_dir().join("bincode_test_overwrite");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();
        fs::write(tmp.join("test.txt"), "old content\n").unwrap();

        let response = r#"{"tool": "write_file", "path": "test.txt", "content": "new content\n"}"#;
        let changes = execute_tools(response, &tmp);

        assert_eq!(changes.len(), 1);
        assert!(matches!(changes[0].status, FileChangeStatus::Modified));
        assert!(changes[0].diff.contains("-"));
        assert!(changes[0].diff.contains("+"));
        assert!(fs::read_to_string(tmp.join("test.txt")).unwrap().contains("new"));

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_execute_tools_delete_file() {
        let tmp = std::env::temp_dir().join("bincode_test_delete");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();
        fs::write(tmp.join("to_delete.txt"), "content\n").unwrap();

        let response = r#"{"tool": "delete_file", "path": "to_delete.txt"}"#;
        let changes = execute_tools(response, &tmp);

        assert_eq!(changes.len(), 1);
        assert!(matches!(changes[0].status, FileChangeStatus::Removed));
        assert!(!tmp.join("to_delete.txt").exists());

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_execute_tools_ignores_non_tool_json() {
        let tmp = std::env::temp_dir().join("bincode_test_ignore");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        let response = r#"Here is some text.
{"some": "random", "json": "here"}
{"tool": "write_file", "path": "real.txt", "content": "real\n"}
More text."#;
        let changes = execute_tools(response, &tmp);

        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].path, "real.txt");

        let _ = fs::remove_dir_all(&tmp);
    }
}
