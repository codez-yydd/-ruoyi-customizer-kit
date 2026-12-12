// 子智能体协作说明：递归扫描 agents/ 目录，生成说明文本并注入 AGENTS.md。
//
// 设计：
// - 数据源：kit 根目录 agents/（含 claude/、codex/、kimi/、zcode/ 子目录）下递归扫描的 *.md / *.toml
//   （每个文件含 YAML frontmatter：name + description）；多套客户端定义 name 相同，
//   按 name 去重（保留首个命中）
// - 说明文本：静态框架模板（sub-agents-framework.md）+ 动态扫描出的各智能体小节
// - 注入：写入项目根 AGENTS.md，用首尾 HTML 注释标记包裹，幂等可重复执行
// - 用户可在前端预览并修改 sub_agents_description，修改后的文本优先使用

use crate::core::paths;
use crate::core::CustomizeParams;
use std::path::{Path, PathBuf};

const BEGIN_MARKER: &str = "<!-- SUB_AGENTS_RULES_BEGIN -->";
const END_MARKER: &str = "<!-- SUB_AGENTS_RULES_END -->";

/// 解析 kit 根目录 agents/。
/// 开发态直接用仓库根 agents/（CARGO_MANIFEST_DIR/../agents）；
/// 打包态走 core::paths 统一解析链（agents/ 打包进 resource_dir，
/// Windows 与 exe 同目录、macOS/Linux 布局由注入基址覆盖），最终兜底 current_dir/agents。
pub(crate) fn agents_source_dir() -> PathBuf {
    let primary = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("agents");
    if cfg!(debug_assertions) && primary.is_dir() {
        return primary;
    }
    paths::resolve_dir("agents").unwrap_or(primary)
}

/// 解析子智能体框架模板，走 core::paths 统一解析链。
fn framework_template_path() -> PathBuf {
    paths::resolve("templates/ruoyi-vue/ai-rules/sub-agents-framework.md")
}

/// 递归扫描 agents/ 目录（含子目录）下所有 *.md / *.toml，返回 (name, description) 列表，
/// 按 name 字母序排列。解析各文件首部 YAML frontmatter 中的 name 与 description
/// 字段；缺失则跳过该文件。多套客户端定义 name 相同，按 name 去重（保留首个命中）。
fn scan_agents() -> Vec<(String, String)> {
    // BTreeMap 以 name 为键：天然去重（or_insert 保留首个命中）且迭代即字母序
    let mut found: std::collections::BTreeMap<String, String> = std::collections::BTreeMap::new();
    walk_agent_files(&agents_source_dir(), &mut found);
    found.into_iter().collect()
}

/// 递归遍历 dir 下所有 *.md / *.toml 文件并解析 frontmatter，结果按 name 去重写入 out。
/// 非 frontmatter 文件（如 zcode/AGENTS.md、claude/CLAUDE.md、kimi/AGENTS.md）解析出空 name，自然跳过。
/// read_dir 的遍历顺序不作保证，因此先收集全部路径并按字典序排序后再解析，
/// 使「同 name 去重保留首个命中」跨环境确定为路径靠前的文件（claude/ 先于 kimi/、zcode/）。
fn walk_agent_files(dir: &Path, out: &mut std::collections::BTreeMap<String, String>) {
    let mut paths = Vec::new();
    collect_agent_paths(dir, &mut paths);
    paths.sort();
    for path in paths {
        let content = match std::fs::read_to_string(&path) {
            Ok(c) => c,
            Err(_) => continue,
        };
        let (name, desc) = if path.extension().and_then(|s| s.to_str()) == Some("toml") {
            let Ok(value) = toml::from_str::<toml::Table>(&content) else { continue; };
            let field = |k: &str| value.get(k).and_then(|v| v.as_str()).unwrap_or_default().to_owned();
            (field("name"), field("description"))
        } else { parse_frontmatter(&content) };
        let name = name.trim();
        if name.is_empty() {
            continue;
        }
        out.entry(name.to_string()).or_insert(desc);
    }
}

/// 递归收集 dir 下所有 *.md / *.toml 文件路径（read_dir 失败的目录直接忽略）。
fn collect_agent_paths(dir: &Path, out: &mut Vec<PathBuf>) {
    let entries = match std::fs::read_dir(dir) {
        Ok(it) => it,
        Err(_) => return,
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_agent_paths(&path, out);
        } else if matches!(path.extension().and_then(|e| e.to_str()), Some("md" | "toml")) {
            out.push(path);
        }
    }
}

/// 从 markdown 文本中解析 YAML frontmatter 的 name 与 description。
/// 仅识别首部 `---` ... `---` 之间的内容，按行前缀匹配，去除两侧引号。
fn parse_frontmatter(content: &str) -> (String, String) {
    let mut name = String::new();
    let mut desc = String::new();
    let lines: Vec<&str> = content.lines().collect();
    // 首行必须是 ---
    if lines.first().map(|l| l.trim()).as_deref() != Some("---") {
        return (name, desc);
    }
    for line in lines.iter().skip(1) {
        let t = line.trim();
        if t == "---" {
            break;
        }
        if let Some(rest) = t.strip_prefix("name:") {
            if name.is_empty() {
                name = unquote(rest.trim()).to_string();
            }
        } else if let Some(rest) = t.strip_prefix("description:") {
            if desc.is_empty() {
                desc = unquote(rest.trim()).to_string();
            }
        }
    }
    (name, desc)
}

/// 去除字符串两侧的成对引号（单引号或双引号）。
fn unquote(s: &str) -> &str {
    let s = s.trim();
    if s.len() >= 2 {
        let bytes = s.as_bytes();
        let (q, n) = (bytes[0] as char, bytes[s.len() - 1] as char);
        if (q == '"' && n == '"') || (q == '\'' && n == '\'') {
            return &s[1..s.len() - 1];
        }
    }
    s
}

/// 组装各智能体小节，填入框架占位符，返回默认说明文本。
pub fn build_default_description() -> Result<String, String> {
    let framework_path = framework_template_path();
    let framework = std::fs::read_to_string(&framework_path)
        .map_err(|e| format!("读取子智能体框架模板失败：{e}"))?;

    let agents = scan_agents();
    let sections = if agents.is_empty() {
        "> 暂未扫描到任何子智能体（请在 agents/ 目录下放置 *.md / *.toml 智能体定义）。".to_string()
    } else {
        agents
            .iter()
            .map(|(name, desc)| {
                let body = if desc.trim().is_empty() {
                    "（该智能体未填写 description）".to_string()
                } else {
                    desc.trim().to_string()
                };
                format!("## {name}\n\n{body}")
            })
            .collect::<Vec<_>>()
            .join("\n\n---\n\n")
    };

    Ok(framework.replace("{{SUB_AGENTS_SECTIONS}}", &sections))
}

/// 向项目根 AGENTS.md 注入子智能体协作说明。
/// - 优先使用 params.sub_agents_description（用户可编辑）；为空则回退动态生成。
/// - 用 BEGIN/END 标记包裹整段，已存在标记则替换，否则追加；AGENTS.md 不存在则新建。
/// - 返回写入标记（1=已写入/替换，0=无变化或内容为空）。
pub fn inject_sub_agents(
    output_root: &Path,
    params: &CustomizeParams,
    log: &dyn Fn(&str),
) -> Result<usize, String> {
    let inner = params.sub_agents_description.trim();
    let inner = if inner.is_empty() {
        let generated = build_default_description()?;
        generated.trim().to_string()
    } else {
        inner.to_string()
    };
    if inner.is_empty() {
        return Ok(0);
    }

    // 仅含首尾标记与正文的核心块（不含额外换行，由调用方控制衔接）
    let marked = format!("{BEGIN_MARKER}\n{inner}\n{END_MARKER}");
    let agents_path = output_root.join("AGENTS.md");

    if agents_path.is_file() {
        let content = crate::utils::file::read_text(&agents_path)
            .ok_or_else(|| format!("读取 {} 失败（UTF-8/GBK 均无法识别）", agents_path.display()))?;
        let new_content = if content.contains(BEGIN_MARKER) {
            // 替换旧标记段（含首尾标记及其中所有内容）
            replace_marker_block(&content, &marked)
        } else {
            // 追加到末尾：确保前面有且仅有一个空行
            let mut c = content.trim_end_matches('\n').to_string();
            c.push_str("\n\n");
            c.push_str(&marked);
            c.push('\n');
            c
        };
        if new_content != content {
            std::fs::write(&agents_path, &new_content)
                .map_err(|e| format!("写入 {} 失败：{e}", agents_path.display()))?;
            log(&format!("已注入子智能体说明：{}", agents_path.display()));
            Ok(1)
        } else {
            Ok(0)
        }
    } else {
        // AGENTS.md 不存在：新建仅含该段的文件
        let new_content = format!("# AI 编码规范\n\n{marked}\n");
        std::fs::write(&agents_path, &new_content)
            .map_err(|e| format!("写入 {} 失败：{e}", agents_path.display()))?;
        log(&format!(
            "已创建并注入子智能体说明：{}",
            agents_path.display()
        ));
        Ok(1)
    }
}

/// 用新的标记段替换 content 中已有的 BEGIN..END 段（含首尾标记及其中所有内容）。
/// 在 begin_idx 之后查找 END，保证 END 落在 BEGIN 之后。
fn replace_marker_block(content: &str, marked: &str) -> String {
    let begin_idx = match content.find(BEGIN_MARKER) {
        Some(i) => i,
        None => return content.to_string(),
    };
    let end_idx = match content[begin_idx..].find(END_MARKER) {
        Some(i) => begin_idx + i + END_MARKER.len(),
        None => return content.to_string(),
    };
    let mut result = String::with_capacity(begin_idx + marked.len() + (content.len() - end_idx));
    result.push_str(&content[..begin_idx]);
    result.push_str(marked);
    result.push_str(&content[end_idx..]);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 默认说明文本应包含已入库的全部智能体小节（含视觉智能体 vision）。
    #[test]
    fn default_description_contains_all_agents() {
        let desc = build_default_description().expect("生成默认子智能体说明失败");
        for name in [
            "architect",
            "code-reviewer",
            "database-reviewer",
            "fullstack-developer",
            "lightweight-developer",
            "project-auditor",
            "project-explorer",
            "senior-fullstack-developer",
            "ui-reviewer",
            "vision",
        ] {
            let heading = format!("## {name}");
            assert!(
                desc.contains(&heading),
                "缺少智能体小节：{name}"
            );
            assert_eq!(
                desc.matches(&heading).count(),
                1,
                "智能体小节应恰好出现一次（不得重复）：{name}"
            );
        }
        assert!(
            desc.contains("主 Agent 不得直接新增、修改或删除项目源码"),
            "应包含主 Agent 不直接参与代码改动的硬性规则"
        );
        assert!(
            desc.contains("简单、局部、低风险任务交给 lightweight-developer"),
            "应包含轻量开发智能体的调度规则"
        );
        assert!(
            desc.contains("只有已有需求事实或代码事实确认属于复杂、高风险实现时，才交给 senior-fullstack-developer"),
            "应包含高级全栈开发智能体的调度规则"
        );
        assert!(
            desc.contains("三个开发角色是互斥选择"),
            "应避免多个开发智能体串行重复实现同一任务"
        );
    }

    /// frontmatter 解析：正确提取 name 与 description，忽略其他字段。
    #[test]
    fn parse_frontmatter_extracts_name_and_description() {
        let content = "---\nname: \"demo\"\ndescription: '测试用说明'\ncolor: green\ntools:\n  - Read\n---\n正文";
        let (name, desc) = parse_frontmatter(content);
        assert_eq!(name, "demo");
        assert_eq!(desc, "测试用说明");
    }

    /// Kimi Code 自定义 Agent 应完整入库，并满足自动选择所需的 name/description 约束。
    #[test]
    fn kimi_agent_definitions_are_valid() {
        let dir = agents_source_dir().join("kimi").join("agents");
        for expected in [
            "architect",
            "code-reviewer",
            "database-reviewer",
            "fullstack-developer",
            "lightweight-developer",
            "project-auditor",
            "project-explorer",
            "senior-fullstack-developer",
            "ui-reviewer",
            "vision",
        ] {
            let path = dir.join(format!("{expected}.md"));
            let content = std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("读取 Kimi Agent {} 失败：{e}", path.display()));
            let (name, desc) = parse_frontmatter(&content);
            assert_eq!(name, expected, "Kimi Agent name 与文件名不一致");
            assert!(!desc.trim().is_empty(), "Kimi Agent description 不能为空");
            assert!(
                content.contains("完整、自包含结果"),
                "Kimi 委派型 Agent 必须声明自包含交付要求：{expected}"
            );
            assert!(
                content.contains("subagents: []"),
                "Kimi 自定义 Agent 应禁止继续递归委派：{expected}"
            );
        }
    }
}
