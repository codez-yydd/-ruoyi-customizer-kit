// 项目级 AI 初始化。预览和生成共用文件清单，只创建新文件，不写入用户全局目录。
use crate::core::{detector, paths, sub_agents, CustomizeParams};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

enum Asset {
    Rules(&'static str),
    Definition(PathBuf),
    Document(&'static str),
}

fn assets(p: &CustomizeParams) -> Result<BTreeMap<String, Asset>, String> {
    let mut assets = BTreeMap::new();
    let mut tools = p.ai_tools.clone();
    if tools.is_empty() {
        tools = vec!["codex".into(), "claude".into()];
    }
    for tool in tools {
        let (path, agents) = match tool.as_str() {
            "codex" => ("AGENTS.md", Some((".codex", "toml"))),
            "claude" => ("CLAUDE.md", Some((".claude", "md"))),
            "kimi" => (".kimi-code/AGENTS.md", Some((".kimi-code", "md"))),
            "zcode" => ("AGENTS.md", Some((".zcode", "md"))),
            "cursor" => (".cursor/rules/ruoyi-forge.mdc", None),
            "copilot" => (".github/copilot-instructions.md", None),
            _ => return Err(format!("未知 AI 工具：{tool}")),
        };
        let template = if tool == "claude" {
            "CLAUDE.md.tmpl"
        } else {
            "AGENTS.md.tmpl"
        };
        assets.insert(path.into(), Asset::Rules(template));
        if let Some((dir, ext)) = agents.filter(|_| p.ai_agents) {
            let source = sub_agents::agents_source_dir().join(&tool).join("agents");
            let mut count = 0;
            for entry in
                std::fs::read_dir(&source).map_err(|e| format!("读取 {tool} 子代理失败：{e}"))?
            {
                let entry = entry.map_err(|e| e.to_string())?;
                let path = entry.path();
                if path.extension().and_then(|x| x.to_str()) == Some(ext) && path.is_file() {
                    let name = entry.file_name();
                    assets.insert(
                        format!("{dir}/agents/{}", name.to_string_lossy()),
                        Asset::Definition(path),
                    );
                    count += 1;
                }
            }
            if count == 0 {
                return Err(format!("未找到 {tool} 子代理定义"));
            }
        }
    }
    if p.ai_docs {
        for doc in ["architecture", "development", "database", "api-conventions"] {
            assets.insert(format!("docs/{doc}.md"), Asset::Document(doc));
        }
    }
    Ok(assets)
}

pub fn targets(p: &CustomizeParams) -> Result<Vec<String>, String> {
    Ok(assets(p)?.into_keys().collect())
}

fn project_docs(root: &Path, p: &CustomizeParams) -> BTreeMap<&'static str, String> {
    let prefix = &p.new_module_prefix;
    let cloud = detector::is_cloud_layout(root);
    let boot = detector::detect_boot_major_version(root)
        .map(|n| n.to_string())
        .unwrap_or_else(|| "（版本见 pom.xml）".into());
    let ui = format!("{prefix}-ui");
    let front = if p.enable_frontend_split {
        format!("{ui}-frontend")
    } else {
        ui.clone()
    };
    let package = [root.join(&front), root.join(&ui), root.join("ruoyi-ui")]
        .iter()
        .find_map(|dir| {
            std::fs::read(dir.join("package.json"))
                .ok()
                .and_then(|raw| serde_json::from_slice::<serde_json::Value>(&raw).ok())
        });
    let client = match (
        package.is_some(),
        p.enable_replace_ui,
        p.ui_template.as_str(),
    ) {
        (false, _, _) => "无独立前端",
        (_, true, "vben-web-ele") => "Vben Admin / Element Plus",
        (_, true, _) => "Arco Design Vue",
        _ => "若依原项目 UI",
    };
    let mut modules = std::fs::read_dir(root)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().join("pom.xml").is_file())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect::<Vec<_>>();
    modules.sort();
    let layout = if cloud {
        "RuoYi-Cloud"
    } else if package.is_some() {
        "RuoYi-Vue"
    } else {
        "RuoYi 单体"
    };
    let orm = if p.enable_mybatis_plus {
        "MyBatis-Plus"
    } else {
        "MyBatis"
    };
    let db = if crate::core::db_dialect::is_postgresql(p) {
        "PostgreSQL"
    } else {
        "MySQL"
    };
    let mut features = vec![];
    if p.enable_oss {
        features.push(format!("OSS ({})", p.oss_provider));
    }
    for (on, name) in [
        (p.enable_uniapp, "UniApp"),
        (p.enable_jwt, "JWT 定制"),
        (p.enable_sms_login, "短信登录"),
        (p.enable_email_login, "邮箱登录"),
        (p.enable_api_encrypt, "接口加密"),
        (p.enable_snowflake_id, "雪花 ID"),
    ] {
        if on {
            features.push(name.into());
        }
    }
    let mut architecture = format!("# 项目架构\n\n- {layout} / Spring Boot {boot} / {orm} / {db}\n- Java 根包 `{}`，模块前缀 `{prefix}`\n- Maven 模块 {}\n- 前端 {client}\n", p.new_package, modules.join("、"));
    if !features.is_empty() {
        architecture.push_str(&format!("- 选用的增强功能 {}\n", features.join("、")));
    }
    let mut development = "# 开发与检查\n\n从根目录执行 `mvn -DskipTests compile` 检查编译，执行 `mvn test` 运行测试。\n".to_owned();
    if cloud {
        development.push_str("\n先启动 Nacos 和 Redis，再用根目录 run.bat 或 run.sh 选择服务。新增服务时同步检查网关路由和注册名。\n");
    }
    if let Some(pkg) = package {
        let pm = if pkg["packageManager"]
            .as_str()
            .is_some_and(|s| s.starts_with("pnpm"))
            || client.starts_with("Vben")
        {
            "pnpm"
        } else {
            "npm"
        };
        development.push_str(&format!("\n进入 `{front}/`，执行 `{pm} install`。"));
        for key in ["dev", "serve", "build", "build:prod", "typecheck", "test"] {
            if pkg["scripts"][key].is_string() {
                development.push_str(&format!("\n- `{pm} run {key}`"));
            }
        }
    }
    let mut database = format!("# 数据库约定\n\n业务库使用 {db} 和 {orm}。变更字段时同步更新实体、Mapper、初始化脚本和升级脚本。用参数绑定传值，禁止把密码写入文档。\n");
    if cloud {
        database.push_str(
            "\nNacos 配置库和 Seata 保留 MySQL。修改业务数据源时核对 Nacos dataId 和目标环境。\n",
        );
    }
    let login = if cloud { "/auth/login" } else { "/login" };
    let api = format!("# API 协作约定\n\n以 `{login}` 为登录入口，核对现有 Controller、权限标识、响应结构和错误码。改动接口时同步更新调用方、字段类型和鉴权测试。{}\n",
        if p.enable_long_id_json_string { "Long 主键按字符串传递，前端避免转换成 Number。" } else { "" });
    BTreeMap::from([
        ("architecture", architecture),
        ("development", development),
        ("database", database),
        ("api-conventions", api),
    ])
}

pub fn generate_ai_rules(
    root: &Path,
    p: &CustomizeParams,
    log: &dyn Fn(&str),
) -> Result<usize, String> {
    use std::io::Write;
    let templates = paths::require_dir("templates/ruoyi-vue/ai-rules", "AI 规范")?;
    let placeholders = build_placeholders(p);
    let docs = project_docs(root, p);
    let mut created = 0;
    for (relative, asset) in assets(p)? {
        let path = root.join(&relative);
        let content = match asset {
            Asset::Definition(file) => {
                std::fs::read_to_string(&file).map_err(|e| format!("读取 {relative} 失败：{e}"))?
            }
            Asset::Document(doc) => docs[doc].clone(),
            Asset::Rules(template) => {
                let raw = std::fs::read_to_string(templates.join(template))
                    .map_err(|e| format!("读取 {template} 失败：{e}"))?;
                let mut text = replace_placeholders(&raw, &placeholders);
                if relative.ends_with(".mdc") {
                    text.insert_str(
                        0,
                        "---\ndescription: 若依项目开发规范\nalwaysApply: true\n---\n\n",
                    );
                }
                for section in ["architecture", "development", "database", "api-conventions"] {
                    text.push_str("\n\n");
                    text.push_str(&docs[section]);
                }
                if p.ai_agents
                    && relative == "AGENTS.md"
                    && (p.ai_tools.is_empty() || p.ai_tools.iter().any(|x| x == "codex"))
                {
                    let rules = std::fs::read_to_string(
                        sub_agents::agents_source_dir().join("codex/AGENTS.md"),
                    )
                    .map_err(|e| format!("读取 Codex 调度说明失败：{e}"))?;
                    text.push_str(&format!("\n\n{rules}"));
                }
                text
            }
        };
        std::fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
        match std::fs::File::create_new(&path) {
            Ok(mut file) => file
                .write_all(content.as_bytes())
                .map_err(|e| format!("写入 {relative} 失败：{e}"))?,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                log(&format!("保留已有文件：{relative}"));
                continue;
            }
            Err(e) => return Err(format!("创建 {relative} 失败：{e}")),
        }
        created += 1;
        log(&format!("已生成 AI 开发文件：{relative}"));
    }
    Ok(created)
}

// ---------- 内部辅助 ----------

/// 构建占位符映射
fn build_placeholders(params: &CustomizeParams) -> HashMap<String, String> {
    let mut map = HashMap::new();
    map.insert("{{PROJECT_NAME}}".into(), params.new_project_name.clone());
    map.insert(
        "{{FRONTEND_TITLE}}".into(),
        if params.frontend_title.is_empty() {
            params.new_project_name.clone()
        } else {
            params.frontend_title.clone()
        },
    );
    // 雪花 ID 规范段（仅开启时输出，关闭则填空串，整段消失）
    map.insert(
        "{{SNOWFLAKE_ID_SECTION}}".into(),
        if params.enable_snowflake_id {
            "# SNOWFLAKE ID RULES\n\n\
             - 主键 ID 统一使用 Hutool 雪花算法生成：`cn.hutool.core.util.IdUtil.getSnowflakeNextId()`。\n\
             - 所有 ServiceImpl 的 `insert` 方法必须在落库前调用 `entity.setId(IdUtil.getSnowflakeNextId())` 手动赋值，禁止依赖数据库自增。\n\
             - 新增业务表时主键策略与此保持一致；MyBatis-Plus 场景下 domain 主键注解使用 `@TableId(type = IdType.INPUT)`。\n\n\
             ---\n"
                .to_string()
        } else {
            String::new()
        },
    );
    map
}

/// 替换文本中的占位符
fn replace_placeholders(content: &str, placeholders: &HashMap<String, String>) -> String {
    let mut result = content.to_string();
    for (key, value) in placeholders {
        result = result.replace(key, value);
    }
    result
}
