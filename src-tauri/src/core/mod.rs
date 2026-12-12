// 核心引擎模块：项目扫描、识别、任务规划、执行、校验、报告
// 本轮实现 scanner（扫描）与 detector（识别）。

pub mod scanner;
pub mod detector;
pub mod paths;
pub mod config_rewrite;
pub mod mybatis_plus;
pub mod uniapp;
pub mod replace_ui;
pub mod wechat;
pub mod ai_rules;
pub mod security;
pub mod sql_customize;
pub mod admin_rename;
pub mod frontend_split;
pub mod oss;
pub mod enhance_util;
pub mod wechat_login;
pub mod sms_login;
pub mod mail;
pub mod captcha_slider;
pub mod api_encrypt;
pub mod generator_config;
pub mod nginx;
pub mod scripts;
pub mod snowflake;
pub mod logback;
pub mod sub_agents;
pub mod web_footer;
pub mod site_settings;
pub mod db_dialect;
pub mod nacos_config;
pub mod cloud_ports;
pub mod new_module;
pub mod pipeline;

// 以下模块为后续阶段预留，本轮仅声明，避免范围过大
pub mod task;
pub mod planner;
pub mod executor;
pub mod validator;
pub mod report;
pub mod delivery;
pub mod diff;
pub mod compile_smoke;
pub mod frontend_smoke;
pub mod health;
pub mod port_check;

use serde::{Deserialize, Serialize};

/// serde 默认值辅助：返回 true（用于新增开关字段兼容旧参数）
fn default_true() -> bool {
    true
}

/// serde 默认值辅助：微信支付模式默认 public-key（V3 公钥模式）
fn default_pay_mode() -> String {
    "public-key".into()
}

/// serde 默认值辅助：商户 API 私钥默认 classpath 路径
fn default_pay_private_key_path() -> String {
    "classpath:cert/apiclient_key.pem".into()
}

/// serde 默认值辅助：微信支付平台公钥默认 classpath 路径
fn default_pay_public_key_path() -> String {
    "classpath:cert/wxp_pub.pem".into()
}

/// serde 默认值辅助：V2 商户证书默认 classpath 路径
fn default_pay_cert_path() -> String {
    "classpath:cert/apiclient_cert.p12".into()
}

/// serde 默认值辅助：OSS 厂商默认阿里云
fn default_oss_provider() -> String {
    "aliyun".into()
}

/// serde 默认值辅助：JWT token 默认有效期 30 分钟
fn default_jwt_expire() -> i32 {
    30
}

/// serde 默认值辅助：后端服务端口默认 8080
fn default_server_port() -> i32 {
    8080
}

/// serde 默认值辅助：后台 UI 模板默认 vben-web-ele
fn default_ui_template() -> String {
    "vben-web-ele".into()
}

/// serde 默认值辅助：短信厂商默认阿里云
fn default_sms_provider() -> String {
    "aliyun".into()
}

/// serde 默认值辅助：短信验证码有效期默认 5 分钟
fn default_sms_expire_minutes() -> i32 {
    5
}

/// serde 默认值辅助：同一手机号每日发码上限默认 10 次
fn default_sms_daily_limit() -> i32 {
    10
}

/// serde 默认值辅助：SMTP 端口默认 465（SSL）
fn default_mail_port() -> i32 {
    465
}

/// serde 默认值辅助：邮箱验证码有效期默认 5 分钟
fn default_email_code_expire_minutes() -> i32 {
    5
}

/// serde 默认值辅助：同一邮箱每日发码上限默认 10 次
fn default_email_daily_limit() -> i32 {
    10
}

/// 官方源码版本信息：拉取官方仓库时记录，随改造参数流转到执行报告与交付文档。
/// 仅用于展示溯源，planner / executor 不消费；旧配置无该字段时为 None，行为完全不变。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SourceVersionInfo {
    /// 实际使用的源站：`gitee` | `github`
    #[serde(default)]
    pub source: String,
    /// 锁定的官方 tag（如 `v3.9.2`）；空串表示跟随官方分支
    #[serde(default)]
    pub tag: String,
    /// 使用的官方分支名（如 `master` / `springboot3`）；tag 模式为空串
    #[serde(default)]
    pub branch: String,
    /// 源码 commit SHA。Gitee git 克隆为精确值（rev-parse HEAD）；
    /// GitHub zip 为 API 查询值（tag sha / 分支 HEAD，下载与查询间官方可能推进，属近似值）
    #[serde(default)]
    pub sha: String,
    /// Spring Boot 完整版本（如 `4.1.0`，取自源码根 pom 的 spring-boot.version）
    #[serde(default)]
    pub boot_version: String,
    /// Java 版本（如 `17` / `1.8`，取自源码根 pom 的 java.version）
    #[serde(default)]
    pub java_version: String,
}

/// 源码版本信息的单行展示文案（执行报告与交付文档共用）。
/// 例：`Gitee · tag v3.9.2 · Spring Boot 4.0.3 · Java 17 · commit <sha>`
pub fn format_source_version_summary(v: &SourceVersionInfo) -> String {
    let mut parts: Vec<String> = Vec::new();
    let host = match v.source.as_str() {
        "gitee" => "Gitee".to_string(),
        "github" => "GitHub".to_string(),
        other if !other.is_empty() => other.to_string(),
        _ => String::new(),
    };
    if !host.is_empty() {
        parts.push(host);
    }
    if !v.tag.is_empty() {
        parts.push(format!("tag {}", v.tag));
    } else if !v.branch.is_empty() {
        parts.push(format!("分支 {}", v.branch));
    }
    if !v.boot_version.is_empty() {
        parts.push(format!("Spring Boot {}", v.boot_version));
    }
    if !v.java_version.is_empty() {
        parts.push(format!("Java {}", v.java_version));
    }
    if !v.sha.is_empty() {
        parts.push(format!("commit {}", v.sha));
    }
    parts.join(" · ")
}

/// serde 默认值辅助：数据库类型默认 mysql（旧配置 JSON 无该字段时兜底）
fn default_db_type() -> String {
    "mysql".into()
}

/// serde 默认值辅助：数据库地址默认 127.0.0.1
fn default_db_host() -> String {
    "127.0.0.1".into()
}

/// serde 默认值辅助：数据库端口默认 3306
fn default_db_port() -> i32 {
    3306
}

/// serde 默认值辅助：数据库账号默认 root
fn default_db_username() -> String {
    "root".into()
}

/// serde 默认值辅助：Redis 地址默认 127.0.0.1
fn default_redis_host() -> String {
    "127.0.0.1".into()
}

/// serde 默认值辅助：Redis 端口默认 6379
fn default_redis_port() -> i32 {
    6379
}

/// serde 默认值辅助：Redis 数据库索引默认 1（与官方若依一致）
fn default_redis_database() -> i32 {
    1
}

/// 用户改造参数
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomizeParams {
    pub original_package: String,
    pub new_package: String,
    pub original_module_prefix: String,
    pub new_module_prefix: String,
    pub original_project_name: String,
    pub new_project_name: String,
    pub frontend_title: String,
    /// 版权年份（如 2024-2026），留空则跳过版权替换
    #[serde(default)]
    pub copyright_year: String,
    /// 版权方名称（如 某某科技），留空则跳过版权替换
    #[serde(default)]
    pub copyright_holder: String,
    /// 页脚版权与 ICP 备案：底部版权栏恒显示、年份动态延续（如 2026 → 2026-2027），
    /// ICP 备案号读后端 application.yaml 的 ruoyi.icp（/webInfo 免登录接口）
    #[serde(default = "default_true")]
    pub enable_footer_icp: bool,
    /// 后台设置页面：一级目录「后台设置 → 站点设置」，运行时维护站点标题/后台 Logo/ICP 备案号
    ///（存 sys_config，保存即时生效；标题/Logo 空值回退打包默认，ICP 回退 yaml）
    #[serde(default = "default_true")]
    pub enable_site_settings: bool,
    pub enable_mybatis_plus: bool,
    pub enable_config_rewrite: bool,
    pub enable_logback_rewrite: bool,
    pub enable_generator_mybatis_plus: bool,
    pub enable_long_id_json_string: bool,
    /// 全局雪花 ID：insert 方法注入 Hutool IdUtil.setId，禁止自增
    #[serde(default)]
    pub enable_snowflake_id: bool,
    pub enable_report: bool,
    /// 补丁包含配置原文，仅显式开启时生成。
    #[serde(default)]
    pub enable_patch: bool,
    /// 生成交付文档 DELIVERY.md（项目概览/端口/启动指南/安全清单），默认开
    #[serde(default = "default_true")]
    pub enable_delivery_doc: bool,
    /// 编译冒烟检查：执行阶段对产物跑 `mvn -q -DskipTests compile` 验证可编译性。
    /// 需本机安装 Maven 与 JDK，未安装时该任务自动 Skipped；默认关。
    #[serde(default)]
    pub enable_compile_check: bool,
    /// 前端构建冒烟检查：执行阶段对产物前端目录跑包管理器 install + build 验证可构建性。
    /// 需本机安装 Node.js（替换 UI 为 vben 时需 pnpm，未装自动跳过）；默认关。
    #[serde(default)]
    pub enable_frontend_build_check: bool,
    /// 清空若依前端首页（views/index.vue）为空白页
    #[serde(default = "default_true")]
    pub enable_clear_home: bool,
    /// 移除顶部栏 github/gitee 外链
    #[serde(default = "default_true")]
    pub enable_remove_github: bool,
    /// 移除顶部栏文档外链（doc.ruoyi/yiidian 等）
    #[serde(default = "default_true")]
    pub enable_remove_docs: bool,
    /// 最终项目存储路径（执行时解压/复制到该目录再改造）
    #[serde(default)]
    pub output_dir: String,
    /// 是否生成 UniApp 小程序项目
    #[serde(default)]
    pub enable_uniapp: bool,
    // ---- 小程序信息（仅 enable_uniapp=true 时有意义） ----
    /// 微信小程序 AppID
    #[serde(default)]
    pub wx_appid: String,
    /// 微信小程序 AppSecret
    #[serde(default)]
    pub wx_appsecret: String,
    // ---- 微信支付配置（仅 enable_uniapp 且 pay_included=true 时生效） ----
    /// 是否引入微信支付（生成 wechat.pay 配置块 + 注入 SDK 依赖 + 配置类）
    #[serde(default)]
    pub pay_included: bool,
    /// 是否开启微信支付（对应 yml enabled 字段）
    #[serde(default)]
    pub pay_enabled: bool,
    /// 支付模式：public-key(V3公钥) | certificate(V3平台证书) | v2(旧模式)
    #[serde(default = "default_pay_mode")]
    pub pay_mode: String,
    /// 支付商户号
    #[serde(default)]
    pub pay_mch_id: String,
    /// 商户证书序列号（V3）
    #[serde(default)]
    pub pay_mch_serial_no: String,
    /// API V3 密钥（V3）
    #[serde(default)]
    pub pay_api_v3_key: String,
    /// 商户 API 私钥路径（V3）
    #[serde(default = "default_pay_private_key_path")]
    pub pay_private_key_path: String,
    /// 微信支付平台公钥 ID（V3 公钥模式）
    #[serde(default)]
    pub pay_public_key_id: String,
    /// 微信支付平台公钥路径（V3 公钥模式）
    #[serde(default = "default_pay_public_key_path")]
    pub pay_public_key_path: String,
    /// API V2 密钥（V2 旧模式）
    #[serde(default)]
    pub pay_api_key: String,
    /// 商户证书路径 apiclient_cert.p12（V2）
    #[serde(default = "default_pay_cert_path")]
    pub pay_cert_path: String,
    /// 支付回调地址（dev/prod 共用）
    #[serde(default)]
    pub pay_notify_url: String,
    // ---- 安全加固 ----
    /// 是否启用安全加固（admin 密码、关闭注册、清除演示账号等）
    #[serde(default)]
    pub enable_security: bool,
    /// admin 新密码明文（留空则不修改密码；不写入报告）
    #[serde(default)]
    pub admin_password: String,
    /// 是否清除演示账号数据（ry / ryadmin 等）
    #[serde(default)]
    pub clean_demo_users: bool,
    // ---- SQL 初始化脚本定制 ----
    /// 是否定制 SQL 初始化脚本（库名替换 / admin 密码 / 清演示 / 清 quartz）
    #[serde(default)]
    pub enable_sql_customize: bool,
    /// 新数据库名。Vue/单体留空则用 new_module_prefix；Cloud 留空则保持官方 ry-cloud
    #[serde(default)]
    pub db_name: String,
    /// 数据库连接地址。空值回落 127.0.0.1；仅 enable_sql_customize 时写入数据源
    #[serde(default = "default_db_host")]
    pub db_host: String,
    /// 数据库端口。0 表示用方言默认（mysql 3306 / postgresql 5432）；仅 enable_sql_customize 时写入
    #[serde(default = "default_db_port")]
    pub db_port: i32,
    /// 数据库账号。空值回落 root；仅 enable_sql_customize 时写入数据源
    #[serde(default = "default_db_username")]
    pub db_username: String,
    /// 数据库密码。可空（空则写入空密码）；不要写入任务 message / 报告明文
    #[serde(default)]
    pub db_password: String,
    /// Cloud 配置库名（兼容 CLI/旧导入）。留空则：有 db_name 用 `{db_name}-config`，否则 ry-config
    #[serde(default)]
    pub config_db_name: String,
    /// Cloud 裁剪微服务模块，合法值仅 gen / job / file / monitor
    #[serde(default)]
    pub remove_modules: Vec<String>,
    /// 改造时新增业务模块短名（如 order / member）。空骨架，不含 CRUD / SQL / 菜单 / feign。
    /// 仅 RuoYi-Cloud 开放，落 {prefix}-modules/；分离版 ruoyi-vue 与单体 ruoyi 禁用。
    #[serde(default)]
    pub new_modules: Vec<String>,
    /// 是否开启 Cloud 自定义模块端口（关闭则从网关端口起依次 +1）
    #[serde(default)]
    pub enable_cloud_custom_ports: bool,
    /// Cloud auth 端口；0 = 走自动递增
    #[serde(default)]
    pub cloud_port_auth: i32,
    /// Cloud system 端口；0 = 走自动递增
    #[serde(default)]
    pub cloud_port_system: i32,
    /// Cloud gen 端口；0 = 走自动递增
    #[serde(default)]
    pub cloud_port_gen: i32,
    /// Cloud job 端口；0 = 走自动递增
    #[serde(default)]
    pub cloud_port_job: i32,
    /// Cloud file 端口；0 = 走自动递增
    #[serde(default)]
    pub cloud_port_file: i32,
    /// Cloud monitor 端口；0 = 走自动递增
    #[serde(default)]
    pub cloud_port_monitor: i32,
    /// 数据库类型：mysql | postgresql。旧配置 JSON 无该字段时默认为 mysql。
    #[serde(default = "default_db_type")]
    pub db_type: String,
    /// 管理员登录账号（留空保持 admin；仅改 user_id=1 种子行，不动 role_key='admin' 权限体系）
    #[serde(default)]
    pub admin_username: String,
    /// 管理员昵称（留空保持 若依；仅改 user_id=1 种子行）
    #[serde(default)]
    pub admin_nickname: String,
    /// 是否清除 quartz 定时任务相关表和数据
    #[serde(default)]
    pub clean_quartz: bool,
    // ---- 项目结构 ----
    /// 是否启用前后端分离（把前端目录拆出根目录，与后端平级）
    #[serde(default)]
    pub enable_frontend_split: bool,
    // ---- AI 规范文件 ----
    /// 是否生成 AI 规范文件（AGENTS.md + CLAUDE.md）
    #[serde(default = "default_true")]
    pub enable_ai_rules: bool,
    /// 空列表保留旧版 AGENTS.md + CLAUDE.md 行为。
    #[serde(default)]
    pub ai_tools: Vec<String>,
    #[serde(default)]
    pub ai_docs: bool,
    #[serde(default)]
    pub ai_agents: bool,
    /// 是否向 AGENTS.md 注入子智能体协作说明
    #[serde(default)]
    pub enable_sub_agents: bool,
    /// 注入 AGENTS.md 的子智能体说明（由扫描 agents/ 生成，可编辑）
    #[serde(default)]
    pub sub_agents_description: String,
    // ---- OSS 对象存储 ----
    /// 是否引入 OSS 对象存储
    #[serde(default)]
    pub enable_oss: bool,
    /// OSS 厂商：aliyun | tencent | minio | qiniu
    #[serde(default = "default_oss_provider")]
    pub oss_provider: String,
    /// endpoint（阿里云/腾讯云区域、MinIO 地址、七牛域名）
    #[serde(default)]
    pub oss_endpoint: String,
    /// bucket 名称
    #[serde(default)]
    pub oss_bucket: String,
    /// accessKey
    #[serde(default)]
    pub oss_access_key: String,
    /// secretKey
    #[serde(default)]
    pub oss_secret_key: String,
    /// 自定义域名（CDN，留空用默认域名）
    #[serde(default)]
    pub oss_custom_domain: String,
    // ---- JWT 定制 ----
    /// 是否定制 JWT 配置
    #[serde(default)]
    pub enable_jwt: bool,
    /// JWT secret（留空则一键生成随机强密钥）
    #[serde(default)]
    pub jwt_secret: String,
    /// token 有效期（分钟），默认 30
    #[serde(default = "default_jwt_expire")]
    pub jwt_expire_minutes: i32,
    // ---- 代码生成器配置 ----
    /// 是否定制代码生成器配置（generator.yml）
    #[serde(default)]
    pub enable_generator_config: bool,
    /// 生成代码作者名
    #[serde(default)]
    pub generator_author: String,
    /// 表前缀（自动去除，逗号分隔，如 sys_,tb_）
    #[serde(default)]
    pub generator_table_prefix: String,
    /// 是否升级 Vue3 模板
    #[serde(default)]
    pub generator_vue3: bool,
    // ---- 部署：Nginx 配置 ----
    /// 是否生成 Nginx 反向代理配置（输出到 output_dir/nginx/）
    #[serde(default)]
    pub enable_nginx_config: bool,
    /// 后端服务端口（Nginx 反代目标 + 启动脚本用，默认 8080）
    #[serde(default = "default_server_port")]
    pub server_port: i32,
    /// 对外域名（留空则用 localhost）
    #[serde(default)]
    pub server_name: String,
    /// 是否启用 HTTPS（生成证书占位段）
    #[serde(default)]
    pub use_https: bool,
    // ---- 部署：启动脚本 ----
    /// 是否生成启动/停止脚本（start.sh/stop.sh/start.bat/stop.bat）
    #[serde(default)]
    pub enable_startup_scripts: bool,
    // ---- 替换后台 UI ----
    /// 是否用预置后台模板（如 vben-web-ele）替换若依原 ruoyi-ui 前端
    /// ruoyi-vue 与 ruoyi-cloud 可用（cloud 复制主模板后再覆盖 cloud-overlay）；单体禁用。
    #[serde(default)]
    pub enable_replace_ui: bool,
    /// 后台 UI 模板标识（对应 templates/ruoyi-vue/ui/{ui_template} 目录名），默认 vben-web-ele
    #[serde(default = "default_ui_template")]
    pub ui_template: String,
    // ---- 增强件：短信登录 ----
    /// 是否启用短信验证码登录（默认关，关闭时零侵入）
    #[serde(default)]
    pub enable_sms_login: bool,
    /// 短信厂商：aliyun | tencent
    #[serde(default = "default_sms_provider")]
    pub sms_provider: String,
    /// 短信签名
    #[serde(default)]
    pub sms_sign_name: String,
    /// 短信 AccessKey
    #[serde(default)]
    pub sms_access_key: String,
    /// 短信 SecretKey（禁止写入 CLI/报告明文）
    #[serde(default)]
    pub sms_secret_key: String,
    /// 短信模板 CODE（阿里 TemplateCode / 腾讯 TemplateId）
    #[serde(default)]
    pub sms_template_code: String,
    /// 腾讯云短信 SdkAppId
    #[serde(default)]
    pub sms_sdk_app_id: String,
    /// 短信验证码有效期（分钟）
    #[serde(default = "default_sms_expire_minutes")]
    pub sms_code_expire_minutes: i32,
    /// 同一手机号每日发码上限
    #[serde(default = "default_sms_daily_limit")]
    pub sms_daily_limit_per_phone: i32,
    // ---- 增强件：滑块验证码 ----
    /// 是否启用 AJ-Captcha 滑块验证码（默认关，保留原 CaptchaController）
    #[serde(default)]
    pub enable_captcha_slider: bool,
    // ---- 增强件：接口 AES ----
    /// 是否启用接口 AES 传输加密（默认关）
    #[serde(default)]
    pub enable_api_encrypt: bool,
    /// AES-128 密钥（16 字节可打印字符；空则执行时随机生成）
    #[serde(default)]
    pub aes_secret: String,
    // ---- 增强件：邮件发送与邮箱验证码登录 ----
    /// 是否启用通用邮件发送能力（Spring Mail + MailService，默认关）
    #[serde(default)]
    pub enable_mail: bool,
    /// 是否启用邮箱验证码登录（依赖 enable_mail，默认关）
    #[serde(default)]
    pub enable_email_login: bool,
    /// SMTP 服务器地址（如 smtp.qq.com / smtp.163.com / smtp.exmail.qq.com）
    #[serde(default)]
    pub mail_host: String,
    /// SMTP 端口（465 SSL / 587 STARTTLS）
    #[serde(default = "default_mail_port")]
    pub mail_port: i32,
    /// SMTP 账号
    #[serde(default)]
    pub mail_username: String,
    /// SMTP 授权码/密码（禁止写入 CLI 输出、报告与交付文档明文）
    #[serde(default)]
    pub mail_password: String,
    /// 发件人地址（留空则用 mail_username）
    #[serde(default)]
    pub mail_from: String,
    /// 发件人显示名（留空则用 frontend_title）
    #[serde(default)]
    pub mail_from_name: String,
    /// 邮箱验证码有效期（分钟）
    #[serde(default = "default_email_code_expire_minutes")]
    pub email_code_expire_minutes: i32,
    /// 同一邮箱每日发码上限
    #[serde(default = "default_email_daily_limit")]
    pub email_daily_limit: i32,
    // ---- 官方源码版本（拉取流程记录，仅展示用） ----
    /// 官方拉取时记录的源码版本信息（来源仓库、tag/分支、SHA、Boot/Java 版本）。
    /// 仅由 report / delivery 消费；None 时报告与交付文档不出现该节，行为完全不变。
    #[serde(default)]
    pub source_version_info: Option<SourceVersionInfo>,
    // ---- 中间件与环境定制（批次 F，默认全关 / 空 = 零改动） ----
    /// 是否定制 Redis 连接（默认关；关闭时各产物 Redis 配置保持工具现状，不受下方字段影响）
    #[serde(default)]
    pub enable_redis_customize: bool,
    /// Redis 地址。默认 127.0.0.1；仅 enable_redis_customize 开启时写入
    #[serde(default = "default_redis_host")]
    pub redis_host: String,
    /// Redis 端口。默认 6379；仅 enable_redis_customize 开启时写入
    #[serde(default = "default_redis_port")]
    pub redis_port: i32,
    /// Redis 数据库索引（0-15）。默认 1；仅 enable_redis_customize 开启时写入
    #[serde(default = "default_redis_database")]
    pub redis_database: i32,
    /// Redis 密码（可空）。禁止写入 CLI / 报告 / 交付文档明文
    #[serde(default)]
    pub redis_password: String,
    /// 上传物理路径（空 = 不改；非空写入分离版 ruoyi.profile 与 Cloud 的 Nacos 上传路径配置）。
    /// 须为绝对路径（Windows 盘符或 / 开头）
    #[serde(default)]
    pub upload_path: String,
    /// Cloud demoEnabled 三态：None = 不改；Some(true/false) 写入 Nacos 配置的 ruoyi.demoEnabled。
    /// 旧配置 JSON 缺字段按 None 回落，行为不变
    #[serde(default)]
    pub demo_enabled: Option<bool>,
    /// Cloud 各微服务 bootstrap.yml 的 Nacos server-addr（空 = 保持官方 127.0.0.1:8848 不改；
    /// 非空改写 discovery 与 config 两处；docker-compose 不动）
    #[serde(default)]
    pub nacos_server_addr: String,
    /// Cloud Nacos 命名空间 ID（空 = 不改；非空写入 bootstrap.yml 的 discovery 与 config namespace，
    /// 并作为 live 发布的 tenant）。官方 bootstrap.yml 无 namespace 字段，非空时才新增
    #[serde(default)]
    pub nacos_namespace: String,
    /// live Nacos 发布登录用户名（空 = 回退官方默认 nacos）。仅用于工具回填运行中的 Nacos，不写入产物文件
    #[serde(default)]
    pub nacos_username: String,
    /// live Nacos 发布登录密码（空 = 回退官方默认 nacos）。禁止写入 CLI / 报告 / 交付文档明文，不写入产物文件
    #[serde(default)]
    pub nacos_password: String,
}

impl Default for CustomizeParams {
    fn default() -> Self {
        Self {
            original_package: String::new(),
            new_package: String::new(),
            original_module_prefix: "ruoyi".into(),
            new_module_prefix: String::new(),
            original_project_name: "ruoyi".into(),
            new_project_name: String::new(),
            frontend_title: String::new(),
            copyright_year: String::new(),
            copyright_holder: String::new(),
            enable_footer_icp: true,
            enable_site_settings: true,
            enable_mybatis_plus: true,
            enable_config_rewrite: true,
            enable_logback_rewrite: true,
            enable_generator_mybatis_plus: true,
            enable_long_id_json_string: true,
            enable_snowflake_id: false,
            enable_report: true,
            enable_patch: false,
            enable_delivery_doc: true,
            enable_compile_check: false,
            enable_frontend_build_check: false,
            enable_clear_home: true,
            enable_remove_github: true,
            enable_remove_docs: true,
            output_dir: String::new(),
            enable_uniapp: false,
            wx_appid: String::new(),
            wx_appsecret: String::new(),
            pay_included: false,
            pay_enabled: false,
            pay_mode: "public-key".into(),
            pay_mch_id: String::new(),
            pay_mch_serial_no: String::new(),
            pay_api_v3_key: String::new(),
            pay_private_key_path: "classpath:cert/apiclient_key.pem".into(),
            pay_public_key_id: String::new(),
            pay_public_key_path: "classpath:cert/wxp_pub.pem".into(),
            pay_api_key: String::new(),
            pay_cert_path: "classpath:cert/apiclient_cert.p12".into(),
            pay_notify_url: String::new(),
            enable_security: false,
            admin_password: String::new(),
            clean_demo_users: false,
            enable_sql_customize: false,
            db_name: String::new(),
            db_host: "127.0.0.1".into(),
            db_port: 3306,
            db_username: "root".into(),
            db_password: String::new(),
            config_db_name: String::new(),
            remove_modules: Vec::new(),
            new_modules: Vec::new(),
            enable_cloud_custom_ports: false,
            cloud_port_auth: 0,
            cloud_port_system: 0,
            cloud_port_gen: 0,
            cloud_port_job: 0,
            cloud_port_file: 0,
            cloud_port_monitor: 0,
            db_type: "mysql".into(),
            admin_username: String::new(),
            admin_nickname: String::new(),
            clean_quartz: false,
            enable_frontend_split: false,
            enable_ai_rules: true,
            ai_tools: Vec::new(),
            ai_docs: false,
            ai_agents: false,
            enable_sub_agents: false,
            sub_agents_description: String::new(),
            enable_oss: false,
            oss_provider: "aliyun".into(),
            oss_endpoint: String::new(),
            oss_bucket: String::new(),
            oss_access_key: String::new(),
            oss_secret_key: String::new(),
            oss_custom_domain: String::new(),
            enable_jwt: false,
            jwt_secret: String::new(),
            jwt_expire_minutes: 30,
            enable_generator_config: false,
            generator_author: String::new(),
            generator_table_prefix: String::new(),
            generator_vue3: false,
            enable_nginx_config: false,
            server_port: 8080,
            server_name: String::new(),
            use_https: false,
            enable_startup_scripts: false,
            enable_replace_ui: false,
            ui_template: "vben-web-ele".into(),
            enable_sms_login: false,
            sms_provider: "aliyun".into(),
            sms_sign_name: String::new(),
            sms_access_key: String::new(),
            sms_secret_key: String::new(),
            sms_template_code: String::new(),
            sms_sdk_app_id: String::new(),
            sms_code_expire_minutes: 5,
            sms_daily_limit_per_phone: 10,
            enable_captcha_slider: false,
            enable_api_encrypt: false,
            aes_secret: String::new(),
            enable_mail: false,
            enable_email_login: false,
            mail_host: String::new(),
            mail_port: 465,
            mail_username: String::new(),
            mail_password: String::new(),
            mail_from: String::new(),
            mail_from_name: String::new(),
            email_code_expire_minutes: 5,
            email_daily_limit: 10,
            source_version_info: None,
            enable_redis_customize: false,
            redis_host: "127.0.0.1".into(),
            redis_port: 6379,
            redis_database: 1,
            redis_password: String::new(),
            upload_path: String::new(),
            demo_enabled: None,
            nacos_server_addr: String::new(),
            nacos_namespace: String::new(),
            nacos_username: String::new(),
            nacos_password: String::new(),
        }
    }
}

impl CustomizeParams {
    /// 校验参数合法性，返回首个错误（无错误返回 None）。
    /// 规则：新包名须符合 Java package 规范；新模块前缀须符合 Maven artifactId 规范；
    /// 新包名不能与原包名相同；新模块前缀不能与原前缀相同。
    pub fn validate(&self) -> Option<String> {
        if let Some(tool) = self.ai_tools.iter().find(|t| !matches!(t.as_str(), "codex" | "claude" | "kimi" | "zcode" | "cursor" | "copilot")) {
            return Some(format!("不支持的 AI 工具：{tool}"));
        }
        if !is_valid_java_package(&self.new_package) {
            return Some(format!("新包名「{}」不合法：须为小写字母/数字/点号/下划线/$ 组成，每段以字母开头", self.new_package));
        }
        if self.new_package == self.original_package && !self.new_package.is_empty() {
            return Some("新包名与原包名相同，无需修改".into());
        }
        if !is_valid_artifact_id(&self.new_module_prefix) {
            return Some(format!(
                "新模块前缀「{}」不合法：须为小写字母/数字/横线/下划线组成，以字母开头",
                self.new_module_prefix
            ));
        }
        if self.new_module_prefix == self.original_module_prefix && !self.new_module_prefix.is_empty()
        {
            return Some("新模块前缀与原前缀相同，无需修改".into());
        }
        if self.frontend_title.is_empty() {
            return Some("前端标题不能为空".into());
        }
        let db_type = self.db_type.trim().to_ascii_lowercase();
        if db_type != "mysql" && db_type != "postgresql" {
            return Some(format!(
                "数据库类型「{}」不合法：仅支持 mysql 或 postgresql",
                self.db_type
            ));
        }
        // 输出目录已存在且非空时拒绝：重复执行会把新旧两套前缀目录混在一起产生脏数据
        // （目录存在但为空属于用户预建目录，允许）
        if !self.output_dir.trim().is_empty() {
            let out = std::path::Path::new(self.output_dir.trim());
            if out.exists() && !out.is_dir() {
                return Some("输出路径必须是目录".into());
            }
            if out.is_dir() {
                if let Ok(mut entries) = std::fs::read_dir(out) {
                    if entries.next().is_some() {
                        return Some(format!(
                            "输出目录 {} 已存在且非空：重复执行会与已有内容混合产生脏数据，请更换输出目录或清空后重试",
                            out.display()
                        ));
                    }
                }
            }
        }
        // UniApp 模块前缀校验
        if self.enable_uniapp {
            if self.new_module_prefix.is_empty() {
                return Some("生成 UniApp 项目时，新模块前缀不能为空".into());
            }
            if !is_valid_uniapp_prefix(&self.new_module_prefix) {
                return Some(format!(
                    "新模块前缀「{}」不适合作为 UniApp 目录名：只能包含小写字母、数字和短横线，不能以短横线开头或结尾",
                    self.new_module_prefix
                ));
            }
        }
        // 管理员账号/昵称校验（非空时才校验；值会写入 SQL 字符串字面量，须防注入）
        if !self.admin_username.is_empty() && !is_valid_admin_username(&self.admin_username) {
            return Some(format!(
                "管理员账号「{}」不合法：须为 2-30 位字母/数字/下划线/点号/横线",
                self.admin_username
            ));
        }
        if !self.admin_nickname.is_empty() {
            let n = self.admin_nickname.chars().count();
            if !(2..=30).contains(&n) {
                return Some("管理员昵称须为 2-30 个字符".into());
            }
            if self.admin_nickname.contains('\'') || self.admin_nickname.contains('\\') {
                return Some("管理员昵称不能包含单引号或反斜杠".into());
            }
        }
        // JWT secret 字符集校验：secret 会被拼进 yaml 行与 Java 字符串常量
        // （TokenConstants 的 SECRET = "..."），`$` 会被正则当捕获组、引号/反斜杠破坏字符串字面量、
        // 空白破坏 yaml 行结构，必须提前拒绝
        if !self.jwt_secret.is_empty() && !is_valid_jwt_secret(&self.jwt_secret) {
            return Some(format!(
                "JWT 密钥「{}」不合法：仅允许字母、数字与 _ @ . - + * / = ! # % ^ &，不能包含 $ 引号 反斜杠或空白",
                self.jwt_secret
            ));
        }
        // 数据库名字符集校验：库名会直接拼进 CREATE DATABASE / USE 与 jdbc url，
        // 仅允许字母、数字、下划线（与 admin_username 的校验风格一致，防 SQL 注入）
        if !self.db_name.is_empty() && !is_valid_db_name(&self.db_name) {
            return Some(format!(
                "数据库名「{}」不合法：仅允许字母、数字、下划线",
                self.db_name
            ));
        }
        if !self.config_db_name.is_empty() && !is_valid_db_name(&self.config_db_name) {
            return Some(format!(
                "Cloud 配置库名「{}」不合法：仅允许字母、数字、下划线",
                self.config_db_name
            ));
        }
        if let Some(err) = validate_remove_modules(&self.remove_modules) {
            return Some(err);
        }
        let mut new_mods = self.new_modules.clone();
        if let Some(err) = crate::core::new_module::validate_new_modules(&mut new_mods, &self.remove_modules) {
            return Some(err);
        }
        if let Some(err) = crate::core::cloud_ports::validate_cloud_ports(self) {
            return Some(err);
        }
        if self.enable_sql_customize {
            if self.db_port != 0 && !(1..=65535).contains(&self.db_port) {
                return Some(format!(
                    "数据库端口「{}」不合法：须为 1-65535（0 表示使用默认端口）",
                    self.db_port
                ));
            }
            let host = self.db_host.trim();
            if host.is_empty() {
                // 空值回落 127.0.0.1，不报错
            } else if host.chars().any(|c| c.is_whitespace() || c == '\'' || c == '\\') {
                return Some("数据库地址不能包含空白、单引号或反斜杠".into());
            }
            let user = self.db_username.trim();
            if user.contains('\'') || user.contains('\\') {
                return Some("数据库账号不能包含单引号或反斜杠".into());
            }
        }
        // 邮件发送与邮箱验证码登录（方案 D）：邮箱登录依赖通用邮件能力
        if self.enable_email_login && !self.enable_mail {
            return Some("邮箱验证码登录需要开启邮件发送".into());
        }
        if self.enable_email_login {
            if !(1..=30).contains(&self.email_code_expire_minutes) {
                return Some(format!(
                    "邮箱验证码有效期「{}」不合法：须为 1-30 分钟",
                    self.email_code_expire_minutes
                ));
            }
            if !(1..=100).contains(&self.email_daily_limit) {
                return Some(format!(
                    "邮箱验证码日限额「{}」不合法：须为 1-100 次",
                    self.email_daily_limit
                ));
            }
        }
        if self.enable_mail {
            if !(1..=65535).contains(&self.mail_port) {
                return Some(format!(
                    "SMTP 端口「{}」不合法：须为 1-65535（465 为 SSL，587 为 STARTTLS）",
                    self.mail_port
                ));
            }
            if self.mail_host.trim().is_empty() {
                return Some("已开启邮件发送，SMTP 服务器地址不能为空".into());
            }
            if self.mail_username.trim().is_empty() {
                return Some("已开启邮件发送，SMTP 账号不能为空".into());
            }
            if self.mail_password.is_empty() {
                return Some("已开启邮件发送，SMTP 授权码/密码不能为空".into());
            }
        }
        // Redis 定制（批次 F）：开启后端口 / 数据库索引 / 地址必须合法
        if self.enable_redis_customize {
            if !(1..=65535).contains(&self.redis_port) {
                return Some(format!(
                    "Redis 端口「{}」不合法：须为 1-65535",
                    self.redis_port
                ));
            }
            if !(0..=15).contains(&self.redis_database) {
                return Some(format!(
                    "Redis 数据库索引「{}」不合法：须为 0-15",
                    self.redis_database
                ));
            }
            if self.redis_host.trim().is_empty() {
                return Some("已开启 Redis 定制，Redis 地址不能为空".into());
            }
        }
        // 上传物理路径：非空时必须是绝对路径（Windows 盘符或 / 开头），
        // 相对路径会随服务启动目录漂移，写入产物前拦截
        if !self.upload_path.trim().is_empty() && !is_absolute_fs_path(&self.upload_path) {
            return Some(format!(
                "上传路径「{}」须为绝对路径（Windows 盘符如 D:/upload，或以 / 开头的 Unix 路径）",
                self.upload_path
            ));
        }
        None
    }
}

/// 判断是否为文件系统绝对路径：`/xxx`（Unix / Windows 下混用斜杠），
/// `X:/xxx` / `X:\xxx`（Windows 盘符），`\\server\share`（UNC）。
fn is_absolute_fs_path(p: &str) -> bool {
    let t = p.trim();
    if t.starts_with('/') || t.starts_with("\\\\") {
        return true;
    }
    let bytes = t.as_bytes();
    if bytes.len() >= 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        return matches!(bytes[2], b'/' | b'\\');
    }
    false
}

/// Cloud 允许裁剪的模块（官方核实 2026-09-05：不可裁 gateway/auth/system/common/api）
pub const ALLOWED_CLOUD_REMOVE_MODULES: &[&str] = &["gen", "job", "file", "monitor"];

/// 校验 `remove_modules`：空列表合法；非法值（含 api/common/gateway/auth/system）拒绝。
pub fn validate_remove_modules(modules: &[String]) -> Option<String> {
    for raw in modules {
        let key = raw.trim().to_ascii_lowercase();
        if key.is_empty() {
            continue;
        }
        if !ALLOWED_CLOUD_REMOVE_MODULES.contains(&key.as_str()) {
            return Some(format!(
                "裁剪模块「{raw}」不合法：仅允许 gen / job / file / monitor（不可裁 gateway/auth/system/common/api）"
            ));
        }
    }
    None
}

/// 业务库名（Vue/单体）：填写则用之，否则 `{new_module_prefix}`
pub fn resolve_biz_db_name(params: &CustomizeParams) -> String {
    if params.db_name.is_empty() {
        params.new_module_prefix.clone()
    } else {
        params.db_name.clone()
    }
}

/// Cloud 业务库名：填写 `db_name` 则用之，否则保持官方默认 `ry-cloud`（不用模块前缀）。
pub fn resolve_cloud_biz_db_name(params: &CustomizeParams) -> String {
    if params.db_name.is_empty() {
        "ry-cloud".into()
    } else {
        params.db_name.clone()
    }
}

/// Cloud 配置库名：`config_db_name` 非空优先（兼容 CLI/旧导入）；
/// 否则有 `db_name` 用 `{db_name}-config`；都空则保持官方默认 `ry-config`。
/// 不用模块前缀推导。
pub fn resolve_config_db_name(params: &CustomizeParams) -> String {
    if !params.config_db_name.is_empty() {
        params.config_db_name.clone()
    } else if !params.db_name.is_empty() {
        format!("{}-config", params.db_name)
    } else {
        "ry-config".into()
    }
}

/// 数据库连接地址：去空白后为空则回落 `127.0.0.1`。
pub fn resolve_db_host(params: &CustomizeParams) -> String {
    let host = params.db_host.trim();
    if host.is_empty() {
        "127.0.0.1".into()
    } else {
        host.to_string()
    }
}

/// 数据库端口：`db_port==0` 时 mysql=3306、postgresql=5432；否则用填写值。
pub fn resolve_db_port(params: &CustomizeParams) -> u16 {
    if params.db_port > 0 && params.db_port <= 65535 {
        params.db_port as u16
    } else if params.db_type.trim().eq_ignore_ascii_case("postgresql") {
        5432
    } else {
        3306
    }
}

/// 数据库账号：去空白后为空则回落 `root`。
pub fn resolve_db_username(params: &CustomizeParams) -> String {
    let user = params.db_username.trim();
    if user.is_empty() {
        "root".into()
    } else {
        user.to_string()
    }
}

/// 批次 F：贴近官方风格的裸 YAML 标量——能安全裸写时不加引号
/// （如 `D:/upload`、`127.0.0.1:8848`、`dev-ns`；冒号后无空格的裸标量合法），
/// 命中真正危险序列（`: `、行尾冒号、` #`、首尾空白、指示符开头、控制字符）才
/// 退回 `yaml_quote_scalar` 的双引号形式。demoEnabled 的 true/false 亦走裸写，
/// 避免写出 `"false"` 字符串标量。
pub(crate) fn yaml_plain_scalar(val: &str) -> String {
    if val.is_empty() {
        return String::new();
    }
    let needs_quote = val.contains(": ")
        || val.ends_with(':')
        || val.contains(" #")
        || val.contains(['\n', '\r', '\t'])
        || val.starts_with(' ')
        || val.ends_with(' ')
        || val.starts_with([
            '-', '?', '#', '&', '*', '!', '|', '>', '%', '@', '`', '\'', '"', '[', ']', '{', '}',
            ',',
        ]);
    if !needs_quote {
        return val.to_string();
    }
    yaml_quote_scalar(val)
}

/// YAML 标量：空值保持空白（写成 `key:`）；含特殊字符时加双引号，避免破坏 YAML。
pub(crate) fn yaml_quote_scalar(val: &str) -> String {
    if val.is_empty() {
        return String::new();
    }
    let needs_quote = val.chars().any(|c| {
        matches!(
            c,
            ':' | '#' | '\'' | '"' | '\\' | '{' | '}' | '[' | ']' | ',' | '&' | '*' | '!'
                | '|' | '>' | '%' | '@' | '`' | '\n' | '\r' | '\t'
        )
    }) || val.starts_with(' ')
        || val.ends_with(' ')
        || val.starts_with(['-', '?'])
        || matches!(
            val.to_ascii_lowercase().as_str(),
            "true" | "false" | "null" | "yes" | "no" | "on" | "off"
        );
    if !needs_quote {
        return val.to_string();
    }
    let mut out = String::from("\"");
    for c in val.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}

/// 管理员账号合法性：2-30 位字母/数字/下划线/点号/横线（登录账号语义 + SQL 注入防护）
fn is_valid_admin_username(name: &str) -> bool {
    let re = regex::Regex::new(r"^[a-zA-Z0-9_.\-]{2,30}$").unwrap();
    re.is_match(name)
}

/// JWT secret 合法性：字母、数字与 `_ @ . - + * / = ! # % ^ &`。
/// 明确排除 `$`（security.rs 的替换模板串会把它解析为捕获组）、引号、反斜杠与空白
/// （会破坏 TokenConstants 的 Java 字符串字面量与 yaml 行）。
fn is_valid_jwt_secret(secret: &str) -> bool {
    !secret.is_empty()
        && secret
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '@' | '.' | '-' | '+' | '*' | '/' | '=' | '!' | '#' | '%' | '^' | '&'))
}

/// 数据库名合法性：仅字母、数字、下划线（库名直接拼接 SQL 与 jdbc url，防注入）
fn is_valid_db_name(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Java 包名合法性：每段以字母开头，仅含字母/数字/下划线/$，至少两段（如 com.xxx）
fn is_valid_java_package(pkg: &str) -> bool {
    if pkg.is_empty() {
        return false;
    }
    let re = regex::Regex::new(r"^[a-zA-Z_$][\w$]*(\.[a-zA-Z_$][\w$]*)+$").unwrap();
    re.is_match(pkg) && !pkg.contains("..")
}

/// Maven artifactId 合法性：以字母开头，仅含字母/数字/横线/下划线/点号
fn is_valid_artifact_id(id: &str) -> bool {
    if id.is_empty() {
        return false;
    }
    let re = regex::Regex::new(r"^[a-zA-Z][\w\-.]*$").unwrap();
    re.is_match(id)
}

/// UniApp 目录名合法性：小写字母/数字/短横线，不以短横线开头或结尾
fn is_valid_uniapp_prefix(id: &str) -> bool {
    if id.is_empty() {
        return false;
    }
    let re = regex::Regex::new(r"^[a-z0-9]+(-[a-z0-9]+)*$").unwrap();
    re.is_match(id)
}

/// 识别结果：项目信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectInfo {
    /// 项目根绝对路径
    pub root_path: String,
    /// 项目类型（识别到的模板显示名，如 "RuoYi-Vue"）
    pub project_type: String,
    /// 命中的模板目录名（如 "ruoyi-vue"），由 detect_project 命令填充。
    /// preview/execute 据此加载对应模板，消除主模板名硬编码。
    /// 旧持久化数据可能为空，回退 "ruoyi-vue" 保证向后兼容。
    #[serde(default)]
    pub template_dir: String,
    /// 后端模块名清单（存在的，如 ruoyi-admin / ruoyi-common ...）
    pub backend_modules: Vec<String>,
    /// 前端目录名清单（如 ruoyi-ui）
    pub frontend_dirs: Vec<String>,
    /// 实际存在的配置文件（相对根路径）
    pub config_files: Vec<String>,
    /// 实际存在的 logback 文件（相对根路径）
    pub logback_files: Vec<String>,
    /// 实际存在的代码生成器模板文件（相对根路径）
    pub generator_template_files: Vec<String>,
    /// 识别到的原 Java 包名（如 com.ruoyi）
    pub original_package: String,
    /// 识别到的原模块前缀（如 ruoyi）
    pub original_module_prefix: String,
    /// 识别到的原 artifactId 前缀（如 ruoyi）
    pub original_artifact_prefix: String,
    /// 识别到的 Spring Boot 大版本（如 2 / 3 / 4）；未识别到为 None
    #[serde(default)]
    pub spring_boot_major: Option<u32>,
    /// 识别置信度说明（命中了哪些必备/可选文件）
    pub confidence: Confidence,
    /// 识别时间戳（RFC3339）
    pub detected_at: String,
}

/// 识别置信度
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Confidence {
    /// 必备文件命中数 / 总数
    pub required_hit: usize,
    pub required_total: usize,
    /// 可选文件命中清单
    pub optional_hit: Vec<String>,
    /// 是否达到可识别门槛（必备文件全部命中）
    pub recognized: bool,
    /// 未命中的必备文件（用于 UI 给出明确原因）
    pub missing_required: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 旧 ProjectInfo JSON（无 spring_boot_major）反序列化不报错且为 None
    #[test]
    fn old_project_info_json_defaults_spring_boot_major() {
        let json = r#"{
            "root_path": "/tmp/p",
            "project_type": "RuoYi-Vue",
            "backend_modules": [],
            "frontend_dirs": [],
            "config_files": [],
            "logback_files": [],
            "generator_template_files": [],
            "original_package": "com.ruoyi",
            "original_module_prefix": "ruoyi",
            "original_artifact_prefix": "ruoyi",
            "confidence": {
                "required_hit": 1,
                "required_total": 1,
                "optional_hit": [],
                "recognized": true,
                "missing_required": []
            },
            "detected_at": "2026-01-01T00:00:00+08:00"
        }"#;
        let info: ProjectInfo = serde_json::from_str(json).expect("旧 JSON 应能反序列化");
        assert_eq!(info.spring_boot_major, None);
    }

    #[test]
    fn remove_modules_empty_is_ok() {
        assert!(validate_remove_modules(&[]).is_none());
        assert!(validate_remove_modules(&["gen".into(), "job".into()]).is_none());
    }

    #[test]
    fn remove_modules_rejects_illegal() {
        let err = validate_remove_modules(&["system".into()]).expect("应拒绝");
        assert!(err.contains("system"));
        assert!(validate_remove_modules(&["gateway".into()]).is_some());
        assert!(validate_remove_modules(&["auth".into()]).is_some());
        assert!(validate_remove_modules(&["api".into()]).is_some());
        assert!(validate_remove_modules(&["common".into()]).is_some());
    }

    #[test]
    fn resolve_config_db_name_empty_keeps_official() {
        let mut p = CustomizeParams::default();
        p.new_module_prefix = "demo".into();
        assert_eq!(resolve_config_db_name(&p), "ry-config");
    }

    #[test]
    fn resolve_config_db_name_derives_from_db_name() {
        let mut p = CustomizeParams::default();
        p.new_module_prefix = "demo".into();
        p.db_name = "demo".into();
        assert_eq!(resolve_config_db_name(&p), "demo-config");
    }

    #[test]
    fn resolve_config_db_name_explicit_wins() {
        let mut p = CustomizeParams::default();
        p.new_module_prefix = "demo".into();
        p.db_name = "demo".into();
        p.config_db_name = "custom-cfg".into();
        assert_eq!(resolve_config_db_name(&p), "custom-cfg");
    }

    #[test]
    fn resolve_cloud_biz_db_name_empty_keeps_official() {
        let mut p = CustomizeParams::default();
        p.new_module_prefix = "demo".into();
        assert_eq!(resolve_cloud_biz_db_name(&p), "ry-cloud");
        assert_eq!(resolve_biz_db_name(&p), "demo", "Vue 路径仍按前缀回落");
    }

    #[test]
    fn resolve_cloud_biz_db_name_uses_db_name() {
        let mut p = CustomizeParams::default();
        p.new_module_prefix = "other".into();
        p.db_name = "demo".into();
        assert_eq!(resolve_cloud_biz_db_name(&p), "demo");
        assert_eq!(resolve_biz_db_name(&p), "demo");
    }

    #[test]
    fn resolve_db_conn_defaults_and_fallback() {
        let mut p = CustomizeParams::default();
        assert_eq!(resolve_db_host(&p), "127.0.0.1");
        assert_eq!(resolve_db_port(&p), 3306);
        assert_eq!(resolve_db_username(&p), "root");
        p.db_host = "  ".into();
        p.db_username = String::new();
        p.db_port = 0;
        assert_eq!(resolve_db_host(&p), "127.0.0.1");
        assert_eq!(resolve_db_username(&p), "root");
        assert_eq!(resolve_db_port(&p), 3306);
        p.db_type = "postgresql".into();
        assert_eq!(resolve_db_port(&p), 5432);
        p.db_host = "192.168.1.10".into();
        p.db_port = 3307;
        p.db_username = "app".into();
        assert_eq!(resolve_db_host(&p), "192.168.1.10");
        assert_eq!(resolve_db_port(&p), 3307);
        assert_eq!(resolve_db_username(&p), "app");
    }

    #[test]
    fn old_json_without_db_conn_fields_defaults() {
        let p = CustomizeParams::default();
        let mut v = serde_json::to_value(&p).unwrap();
        let obj = v.as_object_mut().unwrap();
        obj.remove("db_host");
        obj.remove("db_port");
        obj.remove("db_username");
        obj.remove("db_password");
        let loaded: CustomizeParams = serde_json::from_value(v).unwrap();
        assert_eq!(loaded.db_host, "127.0.0.1");
        assert_eq!(loaded.db_port, 3306);
        assert_eq!(loaded.db_username, "root");
        assert_eq!(loaded.db_password, "");
    }

    #[test]
    fn validate_rejects_illegal_db_conn_when_sql_customize() {
        let mut p = CustomizeParams::default();
        p.original_package = "com.ruoyi".into();
        p.new_package = "com.demo".into();
        p.original_module_prefix = "ruoyi".into();
        p.new_module_prefix = "demo".into();
        p.frontend_title = "演示系统".into();
        p.enable_sql_customize = true;
        p.db_port = 70000;
        assert!(p.validate().unwrap().contains("端口"));
        p.db_port = 3306;
        p.db_host = "127.0.0.1 bad".into();
        assert!(p.validate().unwrap().contains("地址"));
        p.db_host = "127.0.0.1".into();
        p.db_username = "ro'ot".into();
        assert!(p.validate().unwrap().contains("账号"));
        p.db_username = "root".into();
        assert!(p.validate().is_none());
    }

    /// 方案 D：邮箱登录依赖邮件发送，开启邮件后 host/账号/授权码必填，端口须 1-65535
    #[test]
    fn validate_mail_dependency_required_fields_and_port_range() {
        let mut p = CustomizeParams::default();
        p.original_package = "com.ruoyi".into();
        p.new_package = "com.demo".into();
        p.original_module_prefix = "ruoyi".into();
        p.new_module_prefix = "demo".into();
        p.frontend_title = "演示系统".into();
        assert!(p.validate().is_none(), "默认全关不应报错");

        p.enable_email_login = true;
        assert!(p
            .validate()
            .unwrap()
            .contains("邮箱验证码登录需要开启邮件发送"));

        p.enable_mail = true;
        assert!(p.validate().unwrap().contains("SMTP 服务器地址"));
        p.mail_host = "smtp.qq.com".into();
        assert!(p.validate().unwrap().contains("SMTP 账号"));
        p.mail_username = "no-reply@example.com".into();
        assert!(p.validate().unwrap().contains("授权码"));
        p.mail_password = "app-code".into();
        assert!(p.validate().is_none());

        p.mail_port = 0;
        assert!(p.validate().unwrap().contains("SMTP 端口"));
        p.mail_port = 70000;
        assert!(p.validate().unwrap().contains("SMTP 端口"));
        p.mail_port = 587;
        assert!(p.validate().is_none());

        p.email_code_expire_minutes = 0;
        assert!(p.validate().unwrap().contains("有效期"));
        p.email_code_expire_minutes = -1;
        assert!(p.validate().unwrap().contains("有效期"));
        p.email_code_expire_minutes = 31;
        assert!(p.validate().unwrap().contains("有效期"));
        p.email_code_expire_minutes = 5;
        p.email_daily_limit = 0;
        assert!(p.validate().unwrap().contains("日限额"));
        p.email_daily_limit = -3;
        assert!(p.validate().unwrap().contains("日限额"));
        p.email_daily_limit = 101;
        assert!(p.validate().unwrap().contains("日限额"));
        p.email_daily_limit = 10;
        assert!(p.validate().is_none());
    }

    /// 旧配置 JSON 无邮件字段时按 serde default 回落，不影响既有工程
    #[test]
    fn old_json_without_mail_fields_defaults() {
        let p = CustomizeParams::default();
        let mut v = serde_json::to_value(&p).unwrap();
        let obj = v.as_object_mut().unwrap();
        for k in [
            "enable_mail",
            "enable_email_login",
            "mail_host",
            "mail_port",
            "mail_username",
            "mail_password",
            "mail_from",
            "mail_from_name",
            "email_code_expire_minutes",
            "email_daily_limit",
        ] {
            obj.remove(k);
        }
        let loaded: CustomizeParams = serde_json::from_value(v).unwrap();
        assert!(!loaded.enable_mail);
        assert!(!loaded.enable_email_login);
        assert_eq!(loaded.mail_port, 465);
        assert_eq!(loaded.email_code_expire_minutes, 5);
        assert_eq!(loaded.email_daily_limit, 10);
    }

    /// 旧配置 JSON 无 source_version_info 时回落 None（旧配置加载不炸、行为不变）
    #[test]
    fn old_json_without_source_version_info_defaults_none() {
        let p = CustomizeParams::default();
        assert!(p.source_version_info.is_none());
        let mut v = serde_json::to_value(&p).unwrap();
        v.as_object_mut().unwrap().remove("source_version_info");
        let loaded: CustomizeParams = serde_json::from_value(v).unwrap();
        assert!(loaded.source_version_info.is_none());
    }

    /// 批次 F：旧配置 JSON 无 Redis / 上传路径 / demoEnabled / Nacos 字段时按 serde default 回落，
    /// 行为与默认参数完全一致（demo_enabled 缺字段 = None = 不改）
    #[test]
    fn old_json_without_batch_f_fields_defaults() {
        let p = CustomizeParams::default();
        let mut v = serde_json::to_value(&p).unwrap();
        let obj = v.as_object_mut().unwrap();
        for k in [
            "enable_redis_customize",
            "redis_host",
            "redis_port",
            "redis_database",
            "redis_password",
            "upload_path",
            "demo_enabled",
            "nacos_server_addr",
            "nacos_namespace",
            "nacos_username",
            "nacos_password",
        ] {
            obj.remove(k);
        }
        let loaded: CustomizeParams = serde_json::from_value(v).unwrap();
        assert!(!loaded.enable_redis_customize);
        assert_eq!(loaded.redis_host, "127.0.0.1");
        assert_eq!(loaded.redis_port, 6379);
        assert_eq!(loaded.redis_database, 1);
        assert_eq!(loaded.redis_password, "");
        assert_eq!(loaded.upload_path, "");
        assert_eq!(loaded.demo_enabled, None);
        assert_eq!(loaded.nacos_server_addr, "");
        assert_eq!(loaded.nacos_namespace, "");
        assert_eq!(loaded.nacos_username, "");
        assert_eq!(loaded.nacos_password, "");
        // 序列化往返：显式 demo_enabled=false 保持（Some(false) 与 None 是两种语义）
        let mut p2 = CustomizeParams::default();
        p2.demo_enabled = Some(false);
        let loaded2: CustomizeParams =
            serde_json::from_str(&serde_json::to_string(&p2).unwrap()).unwrap();
        assert_eq!(loaded2.demo_enabled, Some(false));
    }

    /// 批次 F validate：Redis 定制开启后端口 1-65535 / 索引 0-15 / 地址非空
    #[test]
    fn validate_redis_customize_branches() {
        let mut p = CustomizeParams::default();
        p.original_package = "com.ruoyi".into();
        p.new_package = "com.demo".into();
        p.original_module_prefix = "ruoyi".into();
        p.new_module_prefix = "demo".into();
        p.frontend_title = "演示系统".into();
        // 关闭开关时填了非法值也不校验（关则零改动，字段不生效）
        p.redis_port = 70000;
        p.redis_database = 99;
        p.redis_host = "  ".into();
        assert!(p.validate().is_none(), "开关关闭时不应校验 Redis 字段");

        p.enable_redis_customize = true;
        assert!(p.validate().unwrap().contains("Redis 端口"));
        p.redis_port = 6379;
        assert!(p.validate().unwrap().contains("数据库索引"));
        p.redis_database = 1;
        assert!(p.validate().unwrap().contains("Redis 地址"));
        p.redis_host = "192.168.1.20".into();
        assert!(p.validate().is_none());
        // 边界值合法
        p.redis_port = 1;
        p.redis_database = 0;
        assert!(p.validate().is_none());
        p.redis_port = 65535;
        p.redis_database = 15;
        assert!(p.validate().is_none());
    }

    /// 批次 F validate：upload_path 非空必须是绝对路径（Windows 盘符或 / 开头）
    #[test]
    fn validate_upload_path_requires_absolute() {
        let mut p = CustomizeParams::default();
        p.original_package = "com.ruoyi".into();
        p.new_package = "com.demo".into();
        p.original_module_prefix = "ruoyi".into();
        p.new_module_prefix = "demo".into();
        p.frontend_title = "演示系统".into();
        // 空串 = 不改，合法
        assert!(p.validate().is_none());

        for bad in ["upload/files", "./upload", "D:relative", "upload"] {
            p.upload_path = bad.into();
            let err = p.validate().unwrap_or_default();
            assert!(err.contains("绝对路径"), "相对路径「{bad}」应被拒绝：{err}");
        }
        for ok in ["D:/data/upload", "D:\\data\\upload", "/home/ruoyi/uploadPath", "\\\\nas\\share\\upload"] {
            p.upload_path = ok.into();
            assert!(p.validate().is_none(), "绝对路径「{ok}」应合法");
        }
    }

    /// 旧配置 JSON 无 enable_compile_check 时按 serde default 回落 false（默认关）
    #[test]
    fn old_json_without_enable_compile_check_defaults_false() {
        let p = CustomizeParams::default();
        assert!(!p.enable_compile_check, "编译冒烟默认关");
        let mut v = serde_json::to_value(&p).unwrap();
        v.as_object_mut().unwrap().remove("enable_compile_check");
        let loaded: CustomizeParams = serde_json::from_value(v).unwrap();
        assert!(!loaded.enable_compile_check);
        // 序列化往返：显式 true 保持
        let mut p2 = CustomizeParams::default();
        p2.enable_compile_check = true;
        let loaded2: CustomizeParams =
            serde_json::from_str(&serde_json::to_string(&p2).unwrap()).unwrap();
        assert!(loaded2.enable_compile_check);
    }

    /// 旧配置 JSON 无 enable_frontend_build_check 时按 serde default 回落 false（默认关）
    #[test]
    fn old_json_without_enable_frontend_build_check_defaults_false() {
        let p = CustomizeParams::default();
        assert!(!p.enable_frontend_build_check, "前端构建冒烟默认关");
        let mut v = serde_json::to_value(&p).unwrap();
        v.as_object_mut().unwrap().remove("enable_frontend_build_check");
        let loaded: CustomizeParams = serde_json::from_value(v).unwrap();
        assert!(!loaded.enable_frontend_build_check);
        // 序列化往返：显式 true 保持
        let mut p2 = CustomizeParams::default();
        p2.enable_frontend_build_check = true;
        let loaded2: CustomizeParams =
            serde_json::from_str(&serde_json::to_string(&p2).unwrap()).unwrap();
        assert!(loaded2.enable_frontend_build_check);
    }

    /// source_version_info 序列化往返保持一致（随执行参数透传到报告）
    #[test]
    fn source_version_info_roundtrip() {
        let mut p = CustomizeParams::default();
        p.source_version_info = Some(SourceVersionInfo {
            source: "gitee".into(),
            tag: "v3.9.2".into(),
            branch: String::new(),
            sha: "0123456789abcdef".into(),
            boot_version: "4.0.3".into(),
            java_version: "17".into(),
        });
        let json = serde_json::to_string(&p).unwrap();
        let loaded: CustomizeParams = serde_json::from_str(&json).unwrap();
        let v = loaded.source_version_info.expect("应保留 Some");
        assert_eq!(v.tag, "v3.9.2");
        assert_eq!(v.boot_version, "4.0.3");
        assert_eq!(v.java_version, "17");
        assert_eq!(v.sha, "0123456789abcdef");
    }

    /// 展示行：tag 模式 / 分支模式 / 字段缺失时的降级拼接
    #[test]
    fn format_source_version_summary_tag_branch_and_partial() {
        let tag_mode = SourceVersionInfo {
            source: "gitee".into(),
            tag: "v3.9.2".into(),
            branch: String::new(),
            sha: "abc123".into(),
            boot_version: "4.0.3".into(),
            java_version: "17".into(),
        };
        assert_eq!(
            format_source_version_summary(&tag_mode),
            "Gitee · tag v3.9.2 · Spring Boot 4.0.3 · Java 17 · commit abc123"
        );

        let branch_mode = SourceVersionInfo {
            source: "github".into(),
            tag: String::new(),
            branch: "springboot3".into(),
            sha: String::new(),
            boot_version: "3.5.16".into(),
            java_version: "17".into(),
        };
        assert_eq!(
            format_source_version_summary(&branch_mode),
            "GitHub · 分支 springboot3 · Spring Boot 3.5.16 · Java 17"
        );

        // 极端情形：仅有来源站（其余字段全空），不应出现多余的空段
        let partial = SourceVersionInfo {
            source: "gitee".into(),
            ..SourceVersionInfo::default()
        };
        assert_eq!(format_source_version_summary(&partial), "Gitee");
    }

    #[test]
    fn customize_params_validate_rejects_illegal_remove_modules() {
        let mut p = CustomizeParams::default();
        p.original_package = "com.ruoyi".into();
        p.new_package = "com.demo".into();
        p.original_module_prefix = "ruoyi".into();
        p.new_module_prefix = "demo".into();
        p.new_project_name = "demo".into();
        p.frontend_title = "演示系统".into();
        p.output_dir = "/tmp/out".into();
        p.remove_modules = vec!["system".into()];
        assert!(p.validate().is_some());
        p.remove_modules = vec!["file".into()];
        assert!(p.validate().is_none());
        p.new_modules = vec!["1order".into()];
        assert!(p.validate().is_some());
        p.new_modules = vec!["order".into()];
        assert!(p.validate().is_none());
        p.remove_modules = vec!["gen".into()];
        p.new_modules = vec!["gen".into()];
        assert!(p.validate().unwrap().contains("冲突"));
    }
}
