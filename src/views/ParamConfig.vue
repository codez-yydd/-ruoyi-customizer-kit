<script setup lang="ts">
// 参数配置页：填写改造参数（包名/模块名/标题/输出目录/开关），实时校验合法性。
// 配置分区采用可折叠面板（el-collapse）：核心 4 区默认展开，其余默认折叠；
// 工具栏提供预设方案一键填入推荐开关；折叠状态与当前预设跨会话记忆。
import { computed, reactive, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { storeToRefs } from 'pinia'
// ElMessage/ElMessageBox 是函数式 API，ElementPlusResolver（只处理组件/指令）不自动注入，
// 需手动 import。注意：
// 1. 必须用完整 index.mjs 路径（该子目录无 package.json，bare import 无法解析）
// 2. 必须单独 import 样式（函数式 API 不会自动带样式，否则弹窗无样式）
import { ElMessage } from 'element-plus/es/components/message/index.mjs'
import { ElMessageBox } from 'element-plus/es/components/message-box/index.mjs'
import 'element-plus/es/components/message/style/css'
import 'element-plus/es/components/message-box/style/css'
import type { CollapseModelValue } from 'element-plus'
import { useProjectStore } from '@/stores/project'
import { withoutSecrets } from '@/stores/privacy'
import { useProfilesStore } from '@/stores/profiles'
import type { ProfileEntry } from '@/stores/profiles'
import { Setting, MagicStick, ArrowDown, Link } from '@element-plus/icons-vue'
import { pickSaveDirectory, pickSaveJsonFile, pickOpenJsonFile } from '@/api/dialog'
import { saveConfigJson, loadConfigJson, buildSubAgentsDescription, testConnectivity } from '@/api'
import type { CustomizeParams } from '@/types'
import { FEATURE_PRESETS, type Preset } from '@/constants/presets'
import { isFeatureDisabled, DISABLED_FEATURES, UI_TEMPLATES, getUiTemplateMeta, normalizeUiTemplateKey, DEFAULT_UI_TEMPLATE_KEY } from '@/constants/template-capabilities'
import { openUrl } from '@tauri-apps/plugin-opener'
import { useUiPrefs } from '@/composables/useUiPrefs'

const router = useRouter()
const store = useProjectStore()
const profilesStore = useProfilesStore()
const { projectInfo, params: storedParams, sourceType } = storeToRefs(store)
const historyDialogVisible = ref(false)

// 当前项目命中的模板目录名（ruoyi-vue / ruoyi / ruoyi-cloud），用于按版本裁剪 UI。
// 旧持久化数据可能无 template_dir，回退 'ruoyi-vue'（默认支持全部）。
const templateDir = computed(
  () => projectInfo.value?.template_dir || 'ruoyi-vue'
)
/** 判断某开关在当前项目类型下是否被禁用（禁用则隐藏对应 UI） */
function isDisabled(feature: keyof CustomizeParams): boolean {
  return isFeatureDisabled(templateDir.value, feature)
}

const isCloud = computed(() => templateDir.value === 'ruoyi-cloud')

/** 源仓是否已有独立前端目录（无则可用预置模板生成 {prefix}-ui） */
const hasSourceFrontend = computed(() => (projectInfo.value?.frontend_dirs?.length ?? 0) > 0)
/** 拆仓 Vue / Cloud 且无前端目录：首次进入默认生成预置后台 */
const sourceHasNoFrontend = computed(() => {
  const tpl = templateDir.value
  return (tpl === 'ruoyi-vue' || tpl === 'ruoyi-cloud') && !hasSourceFrontend.value
})

/**
 * 关闭当前项目类型不支持的开关（防御性清理）。
 * 用于：项目类型变化、应用预设、导入配置、应用历史 —— 任何批量覆写 form 之后，
 * 确保不会把单体版不支持的开关（如 enable_uniapp）残留为 true 而被执行。
 */
function sanitizeDisabledFeatures() {
  const disabled = DISABLED_FEATURES[templateDir.value]
  if (disabled) {
    for (const key of disabled) {
      if (key === 'db_type') {
        form.db_type = 'mysql'
      } else if (key === 'new_modules') {
        form.new_modules = []
      } else {
        ;(form[key] as unknown as boolean) = false
      }
    }
  }
  // 纠正无效/空的 UI 模板 key，避免界面显示「未知」
  form.ui_template = normalizeUiTemplateKey(form.ui_template)
}

// UI 偏好：折叠状态 + 当前预设（localStorage 持久化）
const { activeSections, currentPresetKey, setPreset, markCustomized, syncSections, expandSection } =
  useUiPrefs()

// 分区 key 常量（与 el-collapse-item 的 name 对应）
const SECTION = {
  package: 'package',
  frontend: 'frontend',
  output: 'output',
  switches: 'switches',
  security: 'security',
  cloud: 'cloud',
  structure: 'structure',
  oss: 'oss',
  enhance: 'enhance',
  jwt: 'jwt',
  deploy: 'deploy',
  uniapp: 'uniapp',
  replaceUi: 'replaceUi'
} as const

// 默认参数（从识别结果预填原值）
// 开关默认值须与 src-tauri/src/cli/mod.rs 的 default_params() 保持同步
const defaults = (): CustomizeParams => ({
  original_package: projectInfo.value?.original_package || 'com.ruoyi',
  new_package: '',
  original_module_prefix: projectInfo.value?.original_module_prefix || 'ruoyi',
  new_module_prefix: '',
  original_project_name: projectInfo.value?.original_module_prefix || 'ruoyi',
  new_project_name: '',
  frontend_title: '',
  copyright_year: '',
  copyright_holder: '',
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
  output_dir: store.outputDir || '',
  enable_uniapp: false,
  wx_appid: '',
  wx_appsecret: '',
  pay_included: false,
  pay_enabled: false,
  pay_mode: 'public-key',
  pay_mch_id: '',
  pay_mch_serial_no: '',
  pay_api_v3_key: '',
  pay_private_key_path: 'classpath:cert/apiclient_key.pem',
  pay_public_key_id: '',
  pay_public_key_path: 'classpath:cert/wxp_pub.pem',
  pay_api_key: '',
  pay_cert_path: 'classpath:cert/apiclient_cert.p12',
  pay_notify_url: '',
  // 安全加固
  enable_security: false,
  admin_password: '',
  clean_demo_users: false,
  // SQL 定制
  enable_sql_customize: false,
  db_name: '',
  db_host: '127.0.0.1',
  db_port: 3306,
  db_username: 'root',
  db_password: '',
  config_db_name: '',
  remove_modules: [] as string[],
  new_modules: [] as string[],
  enable_cloud_custom_ports: false,
  cloud_port_auth: 0,
  cloud_port_system: 0,
  cloud_port_gen: 0,
  cloud_port_job: 0,
  cloud_port_file: 0,
  cloud_port_monitor: 0,
  db_type: 'mysql',
  admin_username: '',
  admin_nickname: '',
  clean_quartz: false,
  // 项目结构
  enable_frontend_split: false,
  // AI 规范
  enable_ai_rules: true,
  ai_tools: ['codex', 'claude'],
  ai_docs: false,
  ai_agents: false,
  // 子智能体注入
  enable_sub_agents: false,
  sub_agents_description: '',
  // OSS 对象存储
  enable_oss: false,
  oss_provider: 'aliyun',
  oss_endpoint: '',
  oss_bucket: '',
  oss_access_key: '',
  oss_secret_key: '',
  oss_custom_domain: '',
  // JWT 定制
  enable_jwt: false,
  jwt_secret: '',
  jwt_expire_minutes: 30,
  // 代码生成器配置
  enable_generator_config: false,
  generator_author: '',
  generator_table_prefix: '',
  generator_vue3: false,
  // 部署：Nginx
  enable_nginx_config: false,
  server_port: 8080,
  server_name: '',
  use_https: false,
  // 部署：启动脚本
  enable_startup_scripts: false,
  // 替换后台 UI
  enable_replace_ui: false,
  ui_template: DEFAULT_UI_TEMPLATE_KEY,
  enable_sms_login: false,
  sms_provider: 'aliyun',
  sms_sign_name: '',
  sms_access_key: '',
  sms_secret_key: '',
  sms_template_code: '',
  sms_sdk_app_id: '',
  sms_code_expire_minutes: 5,
  sms_daily_limit_per_phone: 10,
  enable_mail: false,
  enable_email_login: false,
  mail_host: '',
  mail_port: 465,
  mail_username: '',
  mail_password: '',
  mail_from: '',
  mail_from_name: '',
  email_code_expire_minutes: 5,
  email_daily_limit: 10,
  enable_captcha_slider: false,
  enable_api_encrypt: false,
  aes_secret: '',
  // 中间件与环境定制（批次 F，默认全关 / 空 = 零改动）
  enable_redis_customize: false,
  redis_host: '127.0.0.1',
  redis_port: 6379,
  redis_database: 1,
  redis_password: '',
  upload_path: '',
  demo_enabled: null,
  nacos_server_addr: '',
  nacos_namespace: '',
  nacos_username: '',
  nacos_password: '',
  // 官方拉取记录的源码版本信息（随参数透传到执行报告与交付文档；本地项目为 null）
  source_version_info: store.sourceVersionInfo ?? null
})

const form = reactive<CustomizeParams>({ ...defaults(), ...storedParams.value, ai_tools: [...(storedParams.value?.ai_tools ?? ['codex', 'claude'])] })
// 历史配置可能缺 ui_template 或值已失效，统一纠正，避免开关旁显示「未知」
form.ui_template = normalizeUiTemplateKey(form.ui_template)
if (!form.db_type) form.db_type = 'mysql'
if (!form.config_db_name) form.config_db_name = ''
if (!form.db_host) form.db_host = '127.0.0.1'
if (typeof form.db_port !== 'number' || form.db_port === 0) {
  form.db_port = form.db_type === 'postgresql' ? 5432 : 3306
}
if (!form.db_username) form.db_username = 'root'
if (form.db_password == null) form.db_password = ''
if (!Array.isArray(form.remove_modules)) form.remove_modules = []
if (!Array.isArray(form.new_modules)) form.new_modules = []
if (form.enable_cloud_custom_ports == null) form.enable_cloud_custom_ports = false
if (typeof form.cloud_port_auth !== 'number') form.cloud_port_auth = 0
if (typeof form.cloud_port_system !== 'number') form.cloud_port_system = 0
if (typeof form.cloud_port_gen !== 'number') form.cloud_port_gen = 0
if (typeof form.cloud_port_job !== 'number') form.cloud_port_job = 0
if (typeof form.cloud_port_file !== 'number') form.cloud_port_file = 0
if (typeof form.cloud_port_monitor !== 'number') form.cloud_port_monitor = 0
if (form.enable_sms_login == null) form.enable_sms_login = false
if (!form.sms_provider) form.sms_provider = 'aliyun'
if (form.sms_sign_name == null) form.sms_sign_name = ''
if (form.sms_access_key == null) form.sms_access_key = ''
if (form.sms_secret_key == null) form.sms_secret_key = ''
if (form.sms_template_code == null) form.sms_template_code = ''
if (form.sms_sdk_app_id == null) form.sms_sdk_app_id = ''
if (typeof form.sms_code_expire_minutes !== 'number') form.sms_code_expire_minutes = 5
if (typeof form.sms_daily_limit_per_phone !== 'number') form.sms_daily_limit_per_phone = 10
if (form.enable_mail == null) form.enable_mail = false
if (form.enable_email_login == null) form.enable_email_login = false
if (form.mail_host == null) form.mail_host = ''
if (typeof form.mail_port !== 'number') form.mail_port = 465
if (form.mail_username == null) form.mail_username = ''
if (form.mail_password == null) form.mail_password = ''
if (form.mail_from == null) form.mail_from = ''
if (form.mail_from_name == null) form.mail_from_name = ''
if (typeof form.email_code_expire_minutes !== 'number') form.email_code_expire_minutes = 5
if (typeof form.email_daily_limit !== 'number') form.email_daily_limit = 10
if (form.enable_captcha_slider == null) form.enable_captcha_slider = false
if (form.enable_api_encrypt == null) form.enable_api_encrypt = false
if (form.aes_secret == null) form.aes_secret = ''
if (form.enable_compile_check == null) form.enable_compile_check = false
if (form.enable_frontend_build_check == null) form.enable_frontend_build_check = false
// 批次 F：旧配置 / 导入缺字段时回落默认（demo_enabled 缺省 = null = 不修改）
if (form.enable_redis_customize == null) form.enable_redis_customize = false
if (!form.redis_host) form.redis_host = '127.0.0.1'
if (typeof form.redis_port !== 'number') form.redis_port = 6379
if (typeof form.redis_database !== 'number') form.redis_database = 1
if (form.redis_password == null) form.redis_password = ''
if (form.upload_path == null) form.upload_path = ''
if (form.demo_enabled === undefined || form.demo_enabled == null) form.demo_enabled = null
if (form.nacos_server_addr == null) form.nacos_server_addr = ''
if (form.nacos_namespace == null) form.nacos_namespace = ''
if (form.nacos_username == null) form.nacos_username = ''
if (form.nacos_password == null) form.nacos_password = ''

// 识别结果变化时重置原值
watch(
  () => projectInfo.value,
  (info) => {
    if (info) {
      form.original_package = info.original_package || 'com.ruoyi'
      form.original_module_prefix = info.original_module_prefix || 'ruoyi'
    }
  }
)

// 合法性校验（前端镜像 Rust 端规则）
const pkgRe = /^[a-zA-Z_$][\w$]*(\.[a-zA-Z_$][\w$]*)+$/
const artifactRe = /^[a-zA-Z][\w\-.]*$/

type CloudPortKey =
  | 'cloud_port_auth'
  | 'cloud_port_system'
  | 'cloud_port_gen'
  | 'cloud_port_job'
  | 'cloud_port_file'
  | 'cloud_port_monitor'

const CLOUD_MODULE_ORDER: Array<{ suffix: string; label: string; key?: CloudPortKey }> = [
  { suffix: 'gateway', label: 'gateway 网关' },
  { suffix: 'auth', label: 'auth 认证', key: 'cloud_port_auth' },
  { suffix: 'system', label: 'system 系统', key: 'cloud_port_system' },
  { suffix: 'gen', label: 'gen 代码生成', key: 'cloud_port_gen' },
  { suffix: 'job', label: 'job 定时任务', key: 'cloud_port_job' },
  { suffix: 'file', label: 'file 文件', key: 'cloud_port_file' },
  { suffix: 'monitor', label: 'monitor 监控', key: 'cloud_port_monitor' }
]

function isCloudModuleRemoved(suffix: string): boolean {
  return form.remove_modules.some((m) => m.trim().toLowerCase() === suffix)
}

/** 与 Rust `resolve_cloud_module_ports` 一致：裁剪不占号，自定义 >0 覆盖，0 回退自动 */
const cloudPortPreview = computed(() => {
  const rows: Array<{ suffix: string; label: string; port: number; auto: boolean }> = []
  let idx = 0
  for (const mod of CLOUD_MODULE_ORDER) {
    if (isCloudModuleRemoved(mod.suffix)) continue
    let port = form.server_port + idx
    let auto = true
    if (mod.suffix === 'gateway') {
      port = form.server_port
    } else if (form.enable_cloud_custom_ports && mod.key) {
      const custom = form[mod.key]
      if (custom > 0) {
        port = custom
        auto = false
      }
    }
    rows.push({ suffix: mod.suffix, label: mod.label, port, auto })
    idx += 1
  }
  const seen = new Set(rows.map((r) => r.suffix))
  for (const raw of form.new_modules || []) {
    const suffix = String(raw).trim().toLowerCase()
    if (!suffix || isCloudModuleRemoved(suffix) || seen.has(suffix)) continue
    seen.add(suffix)
    rows.push({
      suffix,
      label: `${suffix} 新模块`,
      port: form.server_port + idx,
      auto: true
    })
    idx += 1
  }
  return rows
})

const cloudCustomPortFields = computed(() =>
  CLOUD_MODULE_ORDER.filter(
    (m): m is { suffix: string; label: string; key: CloudPortKey } =>
      Boolean(m.key) && !isCloudModuleRemoved(m.suffix)
  )
)

const errors = computed(() => {
  const e: Record<string, string> = {}
  if (!form.new_package) {
    e.new_package = '请输入新包名'
  } else if (!pkgRe.test(form.new_package)) {
    e.new_package = '包名须为小写字母/数字/点号，每段以字母开头，如 com.company.project'
  } else if (form.new_package === form.original_package) {
    e.new_package = '新包名与原包名相同'
  }
  if (!form.new_module_prefix) {
    e.new_module_prefix = '请输入新模块前缀'
  } else if (!artifactRe.test(form.new_module_prefix)) {
    e.new_module_prefix = '前缀须以字母开头，仅含字母/数字/横线/下划线'
  } else if (form.new_module_prefix === form.original_module_prefix) {
    e.new_module_prefix = '新前缀与原前缀相同'
  }
  if (!form.frontend_title) {
    e.frontend_title = '请输入前端标题'
  }
  if (!form.output_dir) {
    e.output_dir = '请选择输出目录'
  }
  // 部署相关校验（启用 Nginx / 启动脚本 / 替换后台 UI 时都需要合法端口）
  // Cloud 网关端口始终需要合法（即使没开 Nginx/启动脚本）
  if (isCloud.value || form.enable_nginx_config || form.enable_startup_scripts || form.enable_replace_ui) {
    if (!form.server_port || form.server_port < 1 || form.server_port > 65535) {
      e.server_port = '端口须在 1-65535 之间'
    }
  }
  if (isCloud.value) {
    const customFields: Array<[keyof CustomizeParams, string]> = [
      ['cloud_port_auth', 'auth'],
      ['cloud_port_system', 'system'],
      ['cloud_port_gen', 'gen'],
      ['cloud_port_job', 'job'],
      ['cloud_port_file', 'file'],
      ['cloud_port_monitor', 'monitor']
    ]
    for (const [key, label] of customFields) {
      const v = form[key] as number
      if (v && (v < 1 || v > 65535)) {
        e[key] = `${label} 端口须在 1-65535 之间，或填 0 表示自动`
      }
    }
    const seen = new Map<number, string>()
    for (const row of cloudPortPreview.value) {
      const prev = seen.get(row.port)
      if (prev) {
        e.cloud_ports = `模块端口重复：${prev} 与 ${row.suffix} 均为 ${row.port}`
      } else {
        seen.set(row.port, row.suffix)
      }
    }
  }
  if (form.enable_nginx_config) {
    // 域名留空合法（默认 localhost），但填了就不应带协议前缀
    const sn = form.server_name.trim()
    if (sn && /^https?:\/\//i.test(sn)) {
      e.server_name = '域名不带 http(s):// 前缀，如 demo.example.com'
    }
  }
  // 管理员账号/昵称（镜像 Rust 端规则；值会写入 SQL 字符串字面量，须防注入）。
  // 仅在 SQL 定制启用时校验：关闭开关后残留的非法值不应阻断「下一步」
  if (form.enable_sql_customize) {
    if (form.admin_username && !/^[a-zA-Z0-9_.-]{2,30}$/.test(form.admin_username)) {
      e.admin_username = '账号须为 2-30 位字母/数字/下划线/点号/横线'
    }
    if (form.admin_nickname) {
      // 与 Rust chars().count() 对齐（JS .length 按 UTF-16 码元计数，emoji 会算 2）
      const len = Array.from(form.admin_nickname).length
      if (len < 2 || len > 30) {
        e.admin_nickname = '昵称须为 2-30 个字符'
      } else if (/['\\]/.test(form.admin_nickname)) {
        e.admin_nickname = '昵称不能包含单引号或反斜杠'
      }
    }
    const host = (form.db_host || '').trim()
    if (host && /[\s'\\]/.test(host)) {
      e.db_host = '地址不能包含空白、单引号或反斜杠'
    }
    if (form.db_port !== 0 && (form.db_port < 1 || form.db_port > 65535)) {
      e.db_port = '端口须为 1-65535'
    }
    if (/['\\]/.test(form.db_username || '')) {
      e.db_username = '账号不能包含单引号或反斜杠'
    }
  }
  // Redis 定制（镜像 Rust validate：开启后端口 1-65535、索引 0-15、地址非空）
  if (form.enable_redis_customize) {
    if (form.redis_port < 1 || form.redis_port > 65535) {
      e.redis_port = '端口须在 1-65535 之间'
    }
    if (form.redis_database < 0 || form.redis_database > 15) {
      e.redis_database = '索引须在 0-15 之间'
    }
    if (!(form.redis_host || '').trim()) {
      e.redis_host = '请输入 Redis 地址'
    }
  }
  // 上传路径：填了就必须是绝对路径（Windows 盘符或 / 开头；与后端 is_absolute_fs_path 一致）
  const upload = (form.upload_path || '').trim()
  if (upload) {
    const isAbs =
      upload.startsWith('/') ||
      upload.startsWith('\\\\') ||
      (/^[a-zA-Z]:[\\/]/.test(upload))
    if (!isAbs) {
      e.upload_path = '须为绝对路径，如 D:/data/upload 或 /home/app/upload'
    }
  }
  return e
})
const valid = computed(() => Object.keys(errors.value).length === 0)

function countTrue(arr: boolean[]): number {
  return arr.filter(Boolean).length
}

// 各可选分区已启用的功能项数量（用于标题徽标）
const sectionCounts = computed(() => ({
  switches: countTrue([
    form.enable_mybatis_plus,
    form.enable_config_rewrite,
    form.enable_logback_rewrite,
    form.enable_generator_mybatis_plus,
    form.enable_long_id_json_string,
    form.enable_snowflake_id,
    form.enable_footer_icp,
    form.enable_site_settings,
    form.enable_clear_home,
    form.enable_remove_github,
    form.enable_remove_docs,
    form.enable_report,
    form.enable_delivery_doc,
    form.enable_compile_check,
    form.enable_frontend_build_check,
    form.enable_uniapp
  ]),
  security: countTrue([form.enable_security, form.enable_sql_customize, form.enable_redis_customize]),
  cloud: form.remove_modules.length + (form.enable_cloud_custom_ports ? 1 : 0) + (Array.isArray(form.new_modules) ? form.new_modules.length : 0) + (form.demo_enabled !== null ? 1 : 0) + ((form.nacos_server_addr || '').trim() ? 1 : 0) + ((form.nacos_namespace || '').trim() ? 1 : 0) + ((form.nacos_username || '').trim() || form.nacos_password ? 1 : 0),
  structure: countTrue([form.enable_frontend_split, form.enable_ai_rules, form.enable_sub_agents]),
  oss: countTrue([form.enable_oss]),
  enhance: countTrue([form.enable_sms_login, form.enable_mail, form.enable_email_login, form.enable_captcha_slider, form.enable_api_encrypt]),
  jwt: countTrue([form.enable_jwt, form.enable_generator_config]),
  deploy: countTrue([form.enable_nginx_config, form.enable_startup_scripts]) + ((form.upload_path || '').trim() ? 1 : 0),
  uniapp: countTrue([form.pay_included]),
  replaceUi: countTrue([form.enable_replace_ui])
}))

// ===== 替换后台 UI：卡片选型 =====
/** 当前选中模板元信息 */
const selectedUiMeta = computed(() => getUiTemplateMeta(form.ui_template))
/** 开启替换 UI 时校正模板 key，避免历史空值显示「未知」 */
watch(
  () => form.enable_replace_ui,
  (on) => {
    if (on) form.ui_template = normalizeUiTemplateKey(form.ui_template)
  }
)

const aiTools = [
  { id: 'codex', label: 'Codex', file: 'AGENTS.md' },
  { id: 'claude', label: 'Claude Code', file: 'CLAUDE.md' },
  { id: 'kimi', label: 'Kimi Code', file: '.kimi-code/AGENTS.md' },
  { id: 'zcode', label: 'ZCode', file: 'AGENTS.md' },
  { id: 'cursor', label: 'Cursor', file: '.cursor/rules/ruoyi-forge.mdc' },
  { id: 'copilot', label: 'GitHub Copilot', file: '.github/copilot-instructions.md' }
]
const supportsAgents = computed(() => form.ai_tools.some(id => ['codex', 'claude', 'kimi', 'zcode'].includes(id)))
function setupAi() {
  form.ai_agents = supportsAgents.value
  form.ai_docs = true
  onSwitchChange()
  ElMessage.success('已配置所选工具，下一步可预览文件清单')
}
watch(() => form.ai_tools, tools => {
  if (!tools?.length) form.ai_tools = ['codex', 'claude']
  if (!supportsAgents.value) form.ai_agents = false
}, { immediate: true, deep: true })
watch(() => form.enable_report, on => { if (!on) form.enable_patch = false })

// ===== 子智能体注入：按 agents/ 扫描生成可预览、可编辑的说明 =====
const subAgentsLoading = ref(false)
/** 重新扫描 agents/ 生成默认说明，覆盖当前预览内容 */
async function regenerateSubAgents() {
  subAgentsLoading.value = true
  try {
    const res = await buildSubAgentsDescription()
    if (res.success) {
      form.sub_agents_description = res.description
    } else {
      ElMessage.warning(res.message || '生成子智能体说明失败')
    }
  } catch (err) {
    ElMessage.warning('生成子智能体说明失败：' + String(err))
  } finally {
    subAgentsLoading.value = false
  }
}
/** 打开开关时若预览为空，自动扫描一次填入默认说明 */
watch(
  () => form.enable_sub_agents,
  (on) => {
    if (on && !form.sub_agents_description.trim()) {
      regenerateSubAgents()
    }
  }
)
/** 点击卡片选中模板 */
function selectUiTemplate(key: string) {
  form.ui_template = key
  form.enable_replace_ui = true
  onSwitchChange()
}
/** 打开当前模板的官方在线 Demo */
async function openUiDemo() {
  const url = selectedUiMeta.value.demoUrl
  if (!url) return
  try {
    await openUrl(url)
  } catch {
    ElMessage.warning('无法打开链接，请手动访问：' + url)
  }
}

// 当前应用的预设对象（用于工具栏状态提示）
const currentPreset = computed(
  () => FEATURE_PRESETS.find((p) => p.key === currentPresetKey.value) || null
)

// 用户是否手动修改过配置（点开关 / 导入 / 应用历史）。
// 用于「已自定义」横幅判定——初始进入页面时为 false，避免因 defaults 默认开关 true 而误显示。
const userModified = ref(false)

/** 折叠面板变化：同步到持久化（el-collapse 的 change 事件值可能是 string | number | string[]） */
function handleCollapseChange(active: CollapseModelValue) {
  const arr = (Array.isArray(active) ? active : [active]).map(String)
  syncSections(arr)
}

/** switch 用户交互变化：标记为已自定义（清空预设标记）。预设/导入的程序化赋值不触发。 */
function onSwitchChange() {
  userModified.value = true
  markCustomized()
}

/** 邮件总开关关闭时联动关掉邮箱验证码登录，避免提交出「邮箱登录需要开启邮件发送」的校验错误 */
function onMailSwitchChange() {
  if (!form.enable_mail) form.enable_email_login = false
  onSwitchChange()
}

/** 智能展开：开关被打开时（含预设/导入触发）自动展开所属分区 */
const TRIGGERS: ReadonlyArray<readonly [() => boolean, string]> = [
  [() => form.enable_oss, SECTION.oss],
  [() => form.enable_sms_login, SECTION.enhance],
  [() => form.enable_mail, SECTION.enhance],
  [() => form.enable_email_login, SECTION.enhance],
  [() => form.enable_captcha_slider, SECTION.enhance],
  [() => form.enable_api_encrypt, SECTION.enhance],
  [() => form.enable_security, SECTION.security],
  [() => form.enable_sql_customize, SECTION.security],
  [() => form.enable_redis_customize, SECTION.security],
  [() => form.enable_jwt, SECTION.jwt],
  [() => form.enable_generator_config, SECTION.jwt],
  [() => form.enable_nginx_config, SECTION.deploy],
  [() => form.enable_startup_scripts, SECTION.deploy],
  [() => form.enable_uniapp, SECTION.uniapp],
  [() => form.pay_included, SECTION.uniapp],
  [() => form.enable_frontend_split, SECTION.structure],
  [() => form.enable_replace_ui, SECTION.replaceUi]
]
TRIGGERS.forEach(([getter, key]) => {
  watch(getter, (v) => {
    if (v) expandSection(key)
  })
})
// Cloud 专属分区始终可见，默认展开（不依赖 SQL/安全开关）
watch(
  isCloud,
  (v) => {
    if (v) expandSection(SECTION.cloud)
  },
  { immediate: true }
)

/**
 * 项目类型变化时（或进入配置页时），强制关闭当前项目类型不支持的开关，
 * 防止上一项目的残留配置（如单体版误留 enable_uniapp=true）被执行。
 * immediate 确保从识别页进入配置页时立即校正一次。
 */
watch(
  templateDir,
  () => {
    sanitizeDisabledFeatures()
  },
  { immediate: true }
)

watch(
  () => form.db_type,
  (t) => {
    if (t === 'postgresql' && form.db_port === 3306) form.db_port = 5432
    else if (t === 'mysql' && form.db_port === 5432) form.db_port = 3306
  }
)

/**
 * 关闭 JWT 开关时清空手填的 secret：输入框随 v-if 隐藏但值会残留在表单里，
 * 残留旧值会在重新开启时误导使用者，也可能随参数误下发到执行引擎
 */
watch(
  () => form.enable_jwt,
  (v) => {
    if (!v) form.jwt_secret = ''
  }
)

// 首次进入（尚无已存参数）：拆仓 Vue/Cloud 且源仓无前端目录时，默认开启生成预置后台
if (!storedParams.value && sourceHasNoFrontend.value && !isDisabled('enable_replace_ui')) {
  form.enable_replace_ui = true
  form.ui_template = normalizeUiTemplateKey(form.ui_template)
}

/** 下拉菜单 command 回调：按 key 查找预设并应用（找不到则静默忽略） */
function handlePresetCommand(key: string) {
  const preset = FEATURE_PRESETS.find((p) => p.key === key)
  if (preset) applyPreset(preset)
}

/** 应用预设方案（只覆盖开关，保留标识字段） */
function applyPreset(preset: Preset) {
  ElMessageBox.confirm(
    `将应用「${preset.name}」预设，会覆盖当前已填写的开关项（包名/模块/标题/输出目录等标识字段保留），是否继续？`,
    '应用预设方案',
    { type: 'warning', confirmButtonText: '应用', cancelButtonText: '取消' }
  )
    .then(() => {
      Object.assign(form, preset.params)
      // 应用预设后，关闭当前项目类型不支持的开关（避免预设把单体版禁用项打开）
      sanitizeDisabledFeatures()
      setPreset(preset)
      ElMessage.success(`已应用「${preset.name}」预设`)
    })
    .catch(() => {})
}

function back() {
  router.push({ name: 'detect' })
}

function goPreview() {
  if (!valid.value) return
  form.new_project_name = form.new_module_prefix // 项目名默认用新前缀
  store.setParams({ ...form })
  store.setOutputDir(form.output_dir)
  router.push({ name: 'preview' })
}

/** 选择输出目录 */
async function chooseOutputDir() {
  const dir = await pickSaveDirectory()
  if (dir) {
    form.output_dir = dir
  }
}

/** 选择上传物理路径（复用输出目录的目录选择器；选择结果为绝对路径） */
async function chooseUploadPath() {
  const dir = await pickSaveDirectory()
  if (dir) {
    form.upload_path = dir
  }
}

/**
 * demoEnabled 三态选择器的本地哨兵：'' = 不修改（demo_enabled=null），
 * 'true' / 'false' 映射布尔。el-option 的 value 类型不接受 null，经此转换。
 */
const demoEnabledSel = computed<string>({
  get: () => (form.demo_enabled === null || form.demo_enabled === undefined ? '' : form.demo_enabled ? 'true' : 'false'),
  set: (v: string) => {
    form.demo_enabled = v === '' ? null : v === 'true'
    onSwitchChange()
  }
})

/** 导出当前配置到 JSON 文件 */
async function exportConfig(full = false) {
  if (full) {
    try {
      await ElMessageBox.confirm(
        '导出的配置文件包含明文密码与密钥，请妥善保管，避免提交到公开仓库。',
        '导出配置',
        { type: 'warning', confirmButtonText: '继续导出', cancelButtonText: '取消' }
      )
    } catch {
      return
    }
  }
  const path = await pickSaveJsonFile(
    `${form.new_module_prefix || 'ruoyi-forge'}-config.json`
  )
  if (!path) return
  try {
    const res = await saveConfigJson(path, full ? { ...form } : withoutSecrets(form))
    if (res.success) {
      ElMessage.success(res.message)
    } else {
      ElMessage.error(res.message)
    }
  } catch (e) {
    ElMessage.error('导出失败：' + String(e))
  }
}

/** 从 JSON 文件导入配置 */
async function importConfig() {
  const path = await pickOpenJsonFile()
  if (!path) return
  try {
    const res = await loadConfigJson(path)
    if (res.success && res.params) {
      // 导入的参数覆盖到表单（保留当前识别出的 original_*，避免被旧配置覆盖）
      const imported = res.params
      Object.assign(form, defaults(), imported)
      // 重新从识别结果回填 original 值，确保和当前项目一致
      if (projectInfo.value) {
        form.original_package = projectInfo.value.original_package || form.original_package
        form.original_module_prefix = projectInfo.value.original_module_prefix || form.original_module_prefix
      }
      // 源码版本信息描述当前项目来源，不随导入配置迁移（保持本次拉取流程记录的值）
      form.source_version_info = store.sourceVersionInfo ?? null
      // 关闭当前项目类型不支持的开关（导入的配置可能含单体版不支持的项）
      sanitizeDisabledFeatures()
      markCustomized()
      userModified.value = true
      ElMessage.success('配置导入成功')
    } else {
      ElMessage.error(res.message)
    }
  } catch (e) {
    ElMessage.error('导入失败：' + String(e))
  }
}

/** 应用一条历史记录到当前表单 */
function applyHistory(entry: ProfileEntry) {
  ElMessageBox.confirm(`应用历史配置「${entry.name}」？当前未保存的填写将被覆盖。`, '确认', {
    type: 'warning'
  })
    .then(() => {
      Object.assign(form, defaults(), entry.params, { ai_tools: [...(entry.params.ai_tools ?? [])], enable_patch: false })
      if (projectInfo.value) {
        form.original_package = projectInfo.value.original_package || form.original_package
        form.original_module_prefix = projectInfo.value.original_module_prefix || form.original_module_prefix
      }
      // 源码版本信息描述当前项目来源，不随历史配置迁移（保持本次拉取流程记录的值）
      form.source_version_info = store.sourceVersionInfo ?? null
      // 关闭当前项目类型不支持的开关（历史配置可能来自其它项目类型）
      sanitizeDisabledFeatures()
      markCustomized()
      userModified.value = true
      historyDialogVisible.value = false
      ElMessage.success('已应用历史配置，请重新填写密码和密钥')
    })
    .catch(() => {})
}

/** 删除一条历史记录 */
function removeHistory(id: string) {
  profilesStore.removeHistory(id)
}

// ===== 外部服务连通性自检（数据库 / SMTP / OSS，仅 TCP 层，不验证账号密码）=====
/** 三处「测试连通」按钮各自的 loading（互不干扰） */
const connectivityLoading = reactive({ db: false, mail: false, oss: false })

/** 按钮旁固定说明（与后端 message 固定后缀同一口径） */
const CONNECTIVITY_HINT = '仅检测网络连通性，不验证账号密码'

/** 数据库探测目标：db_port=0 时按方言回落（mysql 3306 / postgresql 5432，与 README 参数表一致） */
function dbConnectivityTarget(): string {
  const port = form.db_port || (form.db_type === 'postgresql' ? 5432 : 3306)
  return `${(form.db_host || '').trim()}:${port}`
}

/** 执行探测并回显结果：可达 success / 不可达 warning（内容含解析出的 host:port 与后端结论） */
async function runConnectivity(kind: 'db' | 'mail' | 'oss', label: string, target: string) {
  connectivityLoading[kind] = true
  try {
    const res = await testConnectivity(target)
    ElMessageBox.alert(res.message, `${label}连通性：${res.host}:${res.port}`, {
      type: res.reachable ? 'success' : 'warning',
      confirmButtonText: '知道了'
    })
  } catch (e) {
    // 后端解析失败走 Err 通道（中文提示），提示用户修正地址
    ElMessage.warning(`${label}地址无法解析：` + String(e))
  } finally {
    connectivityLoading[kind] = false
  }
}

/** 数据库：host:port（db_port=0 时按方言回落 3306 / 5432） */
function testDbConnectivity() {
  const host = (form.db_host || '').trim()
  if (!host) {
    ElMessage.warning('请先填写数据库地址')
    return
  }
  return runConnectivity('db', '数据库', dbConnectivityTarget())
}

/** 邮件：SMTP host:port */
function testMailConnectivity() {
  const host = (form.mail_host || '').trim()
  if (!host) {
    ElMessage.warning('请先填写 SMTP 服务器地址')
    return
  }
  return runConnectivity('mail', 'SMTP 邮件', `${host}:${form.mail_port}`)
}

/** OSS：endpoint 原值交给后端解析（兼容 URL / 裸域名 / host:port） */
function testOssConnectivity() {
  const endpoint = (form.oss_endpoint || '').trim()
  if (!endpoint) {
    ElMessage.warning('请先填写 Endpoint')
    return
  }
  return runConnectivity('oss', 'OSS', endpoint)
}

/** 前端本地生成一个随机 JWT secret（64 位十六进制）。执行时若留空，后端也会生成。 */
function generateRandomSecret(): string {
  const chars = '0123456789abcdef'
  let s = ''
  const arr = new Uint8Array(32)
  crypto.getRandomValues(arr)
  for (let i = 0; i < arr.length; i++) {
    s += chars[(arr[i] >> 4) & 0xf] + chars[arr[i] & 0xf]
  }
  return s
}

/** AES-128：16 字节可打印密钥（不要用 JWT 的 64 位 hex） */
function generateAesSecret(): string {
  const chars = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789'
  const arr = new Uint8Array(16)
  crypto.getRandomValues(arr)
  let s = ''
  for (let i = 0; i < arr.length; i++) {
    s += chars[arr[i] % chars.length]
  }
  return s
}
</script>

<template>
  <div class="param-config">
    <div class="param-config__body">
    <div class="page-header">
      <div class="page-header__icon">
        <el-icon :size="20"><Setting /></el-icon>
      </div>
      <div>
        <h2 class="page-header__title">参数配置</h2>
        <div class="page-header__subtitle">密码和密钥仅保留在当前会话，刷新或恢复历史后请重新填写。</div>
      </div>
    </div>

    <div class="toolbar">
      <el-button size="small" @click="importConfig">导入配置</el-button>
      <el-button size="small" @click="exportConfig()">脱敏导出</el-button>
      <el-button size="small" @click="exportConfig(true)">完整导出</el-button>
      <el-button size="small" @click="historyDialogVisible = true">历史记录</el-button>
      <!-- 预设方案下拉 -->
      <el-dropdown trigger="click" @command="handlePresetCommand" placement="bottom-start">
        <el-button size="small" type="primary" plain>
          <el-icon class="el-icon--left"><MagicStick /></el-icon>
          预设方案
          <el-icon class="el-icon--right"><ArrowDown /></el-icon>
        </el-button>
        <template #dropdown>
          <el-dropdown-menu>
            <el-dropdown-item
              v-for="p in FEATURE_PRESETS"
              :key="p.key"
              :command="p.key"
            >
              <div class="preset-item">
                <span class="preset-item__icon">{{ p.icon }}</span>
                <div class="preset-item__text">
                  <div class="preset-item__name">{{ p.name }}</div>
                  <div class="preset-item__desc">{{ p.desc }}</div>
                </div>
              </div>
            </el-dropdown-item>
          </el-dropdown-menu>
        </template>
      </el-dropdown>
    </div>

    <!-- 当前预设状态提示 -->
    <div v-if="currentPreset" class="preset-banner">
      <el-icon><MagicStick /></el-icon>
      <span>当前预设：<strong>{{ currentPreset.icon }} {{ currentPreset.name }}</strong></span>
      <span class="preset-banner__hint">手动修改开关后将变为「已自定义」</span>
    </div>
    <div v-else-if="userModified" class="preset-banner preset-banner--custom">
      <span>当前配置：<strong>已自定义</strong></span>
    </div>

    <div class="rf-card">
      <el-form label-width="140px" label-position="right">
        <el-collapse :model-value="activeSections" @change="handleCollapseChange" class="config-collapse">
          <!-- 包名与模块 -->
          <el-collapse-item :name="SECTION.package" title="包名与模块">
            <el-form-item label="原包名">
              <el-input :model-value="form.original_package" disabled />
            </el-form-item>
            <el-form-item label="新包名" :error="errors.new_package">
              <el-input v-model="form.new_package" placeholder="如 com.company.project" />
            </el-form-item>
            <el-form-item label="原模块前缀">
              <el-input :model-value="form.original_module_prefix" disabled />
            </el-form-item>
            <el-form-item label="新模块前缀" :error="errors.new_module_prefix">
              <el-input v-model="form.new_module_prefix" placeholder="如 demo" />
            </el-form-item>
          </el-collapse-item>

          <!-- 前端 -->
          <el-collapse-item :name="SECTION.frontend" title="前端">
            <el-form-item label="前端标题" :error="errors.frontend_title">
              <el-input v-model="form.frontend_title" placeholder="如 某某管理系统" />
            </el-form-item>
            <el-form-item label="版权年份">
              <el-input v-model="form.copyright_year" placeholder="如 2024-2026，留空则跳过版权替换" />
            </el-form-item>
            <el-form-item label="版权方名称">
              <el-input v-model="form.copyright_holder" placeholder="如 某某科技，留空则用前端标题" />
            </el-form-item>
          </el-collapse-item>

          <!-- 输出 -->
          <el-collapse-item :name="SECTION.output" title="输出">
            <el-form-item label="输出目录" :error="errors.output_dir">
              <div class="output-dir-row">
                <el-input v-model="form.output_dir" placeholder="选择改造后项目的存储位置" disabled />
                <el-button @click="chooseOutputDir">选择</el-button>
              </div>
              <div class="hint muted">
                {{ sourceType === 'zip' ? '执行时将解压到此目录并改造' : '执行时将复制项目到此目录并改造，不修改原始项目' }}
              </div>
            </el-form-item>
          </el-collapse-item>

          <!-- 改造开关 -->
          <el-collapse-item :name="SECTION.switches">
            <template #title>
              <span class="section-title">改造开关</span>
              <el-badge v-if="sectionCounts.switches > 0" :value="`已启用 ${sectionCounts.switches}`" class="section-badge" type="primary" />
            </template>
            <div class="switch-grid">
              <div class="switch-item">
                <div class="switch-item__head">
                  <span class="switch-item__label">集成 MyBatis-Plus</span>
                  <el-switch v-model="form.enable_mybatis_plus" @change="onSwitchChange" />
                </div>
                <div class="switch-item__hint muted">自动加依赖、分页配置类、改造源码继承体系</div>
              </div>
              <div class="switch-item">
                <div class="switch-item__head">
                  <span class="switch-item__label">重构配置文件</span>
                  <el-switch v-model="form.enable_config_rewrite" @change="onSwitchChange" />
                </div>
                <div class="switch-item__hint muted">application → base/dev/prod 三件套</div>
              </div>
              <div class="switch-item">
                <div class="switch-item__head">
                  <span class="switch-item__label">修正 logback 路径</span>
                  <el-switch v-model="form.enable_logback_rewrite" @change="onSwitchChange" />
                </div>
                <div class="switch-item__hint muted">log.path = logs（相对路径）</div>
              </div>
              <div class="switch-item">
                <div class="switch-item__head">
                  <span class="switch-item__label">代码生成器适配</span>
                  <el-switch v-model="form.enable_generator_mybatis_plus" @change="onSwitchChange" />
                </div>
                <div class="switch-item__hint muted">Mapper/Service/Domain 模板适配</div>
              </div>
              <div class="switch-item">
                <div class="switch-item__head">
                  <span class="switch-item__label">Long 主键序列化</span>
                  <el-switch v-model="form.enable_long_id_json_string" @change="onSwitchChange" />
                </div>
                <div class="switch-item__hint muted">避免前端精度丢失</div>
              </div>
              <div class="switch-item">
                <div class="switch-item__head">
                  <span class="switch-item__label">全局雪花ID</span>
                  <el-switch v-model="form.enable_snowflake_id" @change="onSwitchChange" />
                </div>
                <div class="switch-item__hint muted">insert 手动 setId（Hutool 雪花算法），全局禁用自增</div>
              </div>
              <div class="switch-item">
                <div class="switch-item__head">
                  <span class="switch-item__label">后台设置页面</span>
                  <el-switch v-model="form.enable_site_settings" @change="onSwitchChange" />
                </div>
                <div class="switch-item__hint muted">一级目录「后台设置 → 站点设置」，运行时修改站点标题/后台 Logo/ICP 备案号，保存即时生效（存 sys_config，经典、Vben 与 Arco 前端均支持）</div>
              </div>
              <div class="switch-item">
                <div class="switch-item__head">
                  <span class="switch-item__label">页脚版权与 ICP 备案</span>
                  <el-switch v-model="form.enable_footer_icp" @change="onSwitchChange" />
                </div>
                <div class="switch-item__hint muted">底部版权栏恒显示，年份自动延续（2026 → 2026-2027）；ICP 备案号读后端 yaml（/webInfo 接口），备案通过后改配置重启即生效</div>
              </div>
              <div v-if="!isDisabled('enable_clear_home')" class="switch-item">
                <div class="switch-item__head">
                  <span class="switch-item__label">清空首页</span>
                  <el-switch v-model="form.enable_clear_home" @change="onSwitchChange" />
                </div>
                <div class="switch-item__hint muted">清空若依默认首页仪表盘</div>
              </div>
              <div v-if="!isDisabled('enable_remove_github')" class="switch-item">
                <div class="switch-item__head">
                  <span class="switch-item__label">移除 GitHub 外链</span>
                  <el-switch v-model="form.enable_remove_github" @change="onSwitchChange" />
                </div>
                <div class="switch-item__hint muted">移除顶部栏 github/gitee 链接</div>
              </div>
              <div v-if="!isDisabled('enable_remove_docs')" class="switch-item">
                <div class="switch-item__head">
                  <span class="switch-item__label">移除文档外链</span>
                  <el-switch v-model="form.enable_remove_docs" @change="onSwitchChange" />
                </div>
                <div class="switch-item__hint muted">移除顶部栏若依文档链接</div>
              </div>
              <div class="switch-item">
                <div class="switch-item__head">
                  <span class="switch-item__label">生成执行报告</span>
                  <el-switch v-model="form.enable_report" @change="onSwitchChange" />
                </div>
                <div class="switch-item__hint muted">改造后输出 Markdown 报告</div>
              </div>
              <div class="switch-item">
                <div class="switch-item__head">
                  <span class="switch-item__label">导出完整补丁</span>
                  <el-switch v-model="form.enable_patch" :disabled="!form.enable_report" @change="onSwitchChange" />
                </div>
                <div class="switch-item__hint muted">需开启报告并安装 Git。补丁含配置原文和密钥，请勿分享。</div>
              </div>
              <div class="switch-item">
                <div class="switch-item__head">
                  <span class="switch-item__label">生成交付文档</span>
                  <el-switch v-model="form.enable_delivery_doc" @change="onSwitchChange" />
                </div>
                <div class="switch-item__hint muted">改造后输出 DELIVERY.md（项目概览/端口/启动指南/安全清单）</div>
              </div>
              <div class="switch-item">
                <div class="switch-item__head">
                  <span class="switch-item__label">编译冒烟检查</span>
                  <el-switch v-model="form.enable_compile_check" @change="onSwitchChange" />
                </div>
                <div class="switch-item__hint muted">执行阶段对产物跑 mvn compile 验证可编译性；需本机安装 Maven 与 JDK，未安装将自动跳过；首次运行需联网下载依赖，耗时较长。注意：编译冒烟将在本机执行源码中 pom 声明的构建插件，请确认来源可信</div>
              </div>
              <!-- 单体模板无独立前端工程，规划器不会规划前端构建冒烟任务，
                   与 enable_uniapp 同模式按模板能力隐藏（DISABLED_FEATURES） -->
              <div v-if="!isDisabled('enable_frontend_build_check')" class="switch-item">
                <div class="switch-item__head">
                  <span class="switch-item__label">前端构建冒烟检查</span>
                  <el-switch v-model="form.enable_frontend_build_check" @change="onSwitchChange" />
                </div>
                <div class="switch-item__hint muted">执行阶段对产物前端目录跑包管理器 install + build 验证可构建性；需本机安装 Node.js（替换 UI 为 vben 模板时需 pnpm，未装自动跳过）；首次运行需联网下载依赖，耗时较长。注意：构建冒烟将在本机执行前端项目的 install 与 build 脚本，请确认来源可信</div>
              </div>
              <div v-if="!isDisabled('enable_uniapp')" class="switch-item">
                <div class="switch-item__head">
                  <span class="switch-item__label">生成 UniApp 小程序</span>
                  <el-switch v-model="form.enable_uniapp" @change="onSwitchChange" />
                </div>
                <div class="switch-item__hint muted">
                  <template v-if="form.enable_uniapp">
                    将生成：{{ form.new_module_prefix ? `${form.new_module_prefix}-uniapp` : '请先填写新模块前缀' }}
                  </template>
                  <template v-else>含请求封装、登录框架、环境配置</template>
                </div>
              </div>
              <div v-if="!isDisabled('enable_replace_ui')" class="switch-item switch-item--wide">
                <div class="switch-item__head">
                  <span class="switch-item__label">替换后台 UI</span>
                  <el-switch v-model="form.enable_replace_ui" @change="onSwitchChange" />
                </div>
                <div class="switch-item__hint muted">
                  <template v-if="form.enable_replace_ui">
                    已选：{{ selectedUiMeta.label }} → 生成到
                    {{ form.new_module_prefix ? `${form.new_module_prefix}-ui` : '请先填写新模块前缀' }}
                    <template v-if="hasSourceFrontend">（将删除原 ruoyi-ui）</template>
                  </template>
                  <template v-else-if="sourceHasNoFrontend">
                    源仓没有前端目录，关闭后产物将只有后端
                  </template>
                  <template v-else>
                    用现代开源后台替换若依原 ruoyi-ui；开启后点选下方卡片预览并选型（支持多模板扩展）
                  </template>
                </div>

                <!-- 开启后：卡片选型（紧挨开关，避免滚到页面底部才看见） -->
                <div v-if="form.enable_replace_ui" class="ui-picker">
                  <div class="ui-cards">
                    <button
                      v-for="t in UI_TEMPLATES"
                      :key="t.key"
                      type="button"
                      class="ui-card"
                      :class="{ 'ui-card--active': form.ui_template === t.key }"
                      @click="selectUiTemplate(t.key)"
                    >
                      <div class="ui-card__cover">
                        <img :src="`/${t.cover}`" :alt="t.label" @error="(e: Event) => ((e.target as HTMLImageElement).style.opacity = '0.25')" />
                        <span v-if="form.ui_template === t.key" class="ui-card__badge">已选</span>
                      </div>
                      <div class="ui-card__body">
                        <div class="ui-card__title">{{ t.label }}</div>
                        <div class="ui-card__stack">{{ t.stack }}</div>
                        <div class="ui-card__desc">{{ t.desc }}</div>
                      </div>
                    </button>
                  </div>

                  <div class="ui-sync muted">
                    <div>标题 / 版权 / 后端端口会写入所选模板。</div>
                    <el-button size="small" type="primary" plain @click="openUiDemo">
                      <el-icon><Link /></el-icon>&nbsp;在线 Demo
                    </el-button>
                  </div>
                </div>
              </div>
            </div>
          </el-collapse-item>

          <!-- 安全 & SQL -->
          <el-collapse-item :name="SECTION.security">
            <template #title>
              <span class="section-title">安全 &amp; SQL</span>
              <el-badge v-if="sectionCounts.security > 0" :value="`已启用 ${sectionCounts.security}`" class="section-badge" type="primary" />
            </template>
            <div v-if="!isDisabled('db_type')" class="detail-panel" style="margin-bottom: 12px">
              <el-form-item label="数据库类型">
                <el-radio-group v-model="form.db_type" @change="onSwitchChange">
                  <el-radio value="mysql">MySQL</el-radio>
                  <el-radio value="postgresql">PostgreSQL</el-radio>
                </el-radio-group>
                <span class="inline-hint muted">将改写数据源、驱动与分页方言；与下方 SQL 脚本定制相互独立</span>
              </el-form-item>
            </div>
            <div class="switch-grid">
              <div class="switch-item">
                <div class="switch-item__head">
                  <span class="switch-item__label">安全加固</span>
                  <el-switch v-model="form.enable_security" @change="onSwitchChange" />
                </div>
                <div class="switch-item__hint muted">admin 密码、关闭注册、关闭 demo 模式</div>
              </div>
              <div class="switch-item">
                <div class="switch-item__head">
                  <span class="switch-item__label">SQL 脚本定制</span>
                  <el-switch v-model="form.enable_sql_customize" @change="onSwitchChange" />
                </div>
                <div class="switch-item__hint muted">库名、连接、admin 密码、清除演示/quartz 数据</div>
              </div>
              <div class="switch-item">
                <div class="switch-item__head">
                  <span class="switch-item__label">Redis 定制</span>
                  <el-switch v-model="form.enable_redis_customize" @change="onSwitchChange" />
                </div>
                <div class="switch-item__hint muted">
                  {{ isCloud ? '改写 Nacos 配置条目的 redis 连接（需开启配置重构或 SQL 定制任务）' : '改写 application-dev/prod.yaml 的 redis 连接（需开启重构配置文件）' }}
                </div>
              </div>
            </div>

            <!-- Redis 定制详情 -->
            <div v-if="form.enable_redis_customize" class="detail-panel">
              <div class="detail-panel__bar">Redis 连接</div>
              <div class="detail-grid">
                <el-form-item label="Redis 地址" :error="errors.redis_host">
                  <el-input v-model="form.redis_host" placeholder="127.0.0.1" />
                </el-form-item>
                <el-form-item label="端口" :error="errors.redis_port">
                  <el-input-number v-model="form.redis_port" :min="1" :max="65535" />
                </el-form-item>
                <el-form-item label="数据库索引" :error="errors.redis_database">
                  <el-input-number v-model="form.redis_database" :min="0" :max="15" />
                  <span class="inline-hint muted">0-15</span>
                </el-form-item>
                <el-form-item label="Redis 密码">
                  <el-input v-model="form.redis_password" show-password placeholder="留空则写入无密码连接" />
                  <span class="inline-hint muted">不会写入报告与交付文档明文</span>
                </el-form-item>
              </div>
              <div class="detail-tip muted">
                默认关闭时不改任何 Redis 配置；开启后按上方连接写入（Cloud 写入 Nacos 配置条目，分离版 / 单体写入 application-dev/prod.yaml）。
              </div>
            </div>

            <!-- 安全加固 / SQL 定制详情（共用 admin 密码，避免重复输入） -->
            <div v-if="form.enable_security || form.enable_sql_customize" class="detail-panel">
              <div class="detail-grid">
                <el-form-item
                  v-if="form.enable_security || form.enable_sql_customize"
                  label="admin 密码"
                >
                  <el-input v-model="form.admin_password" show-password placeholder="留空则不修改" />
                  <span class="inline-hint muted">安全加固与 SQL 定制共用</span>
                </el-form-item>
                <el-form-item v-if="form.enable_sql_customize" label="新数据库名">
                  <el-input
                    v-model="form.db_name"
                    :placeholder="isCloud ? '留空则保持官方默认 ry-cloud' : `留空则用模块前缀 ${form.new_module_prefix || 'demo'}`"
                  />
                  <span v-if="form.db_type === 'postgresql'" class="inline-hint muted">同时用于 PG 连接 url</span>
                  <span v-else-if="isCloud" class="inline-hint muted">没填则业务库 ry-cloud、配置库 ry-config 都不改；填了则业务库用该名，配置库用 `{库名}-config`</span>
                </el-form-item>
                <el-form-item
                  v-if="form.enable_sql_customize"
                  label="数据库地址"
                  :error="errors.db_host"
                >
                  <el-input v-model="form.db_host" placeholder="127.0.0.1" />
                </el-form-item>
                <el-form-item
                  v-if="form.enable_sql_customize"
                  label="端口"
                  :error="errors.db_port"
                >
                  <div class="conn-test">
                    <el-input-number v-model="form.db_port" :min="1" :max="65535" />
                    <el-button
                      size="small"
                      :loading="connectivityLoading.db"
                      @click="testDbConnectivity"
                    >测试连通</el-button>
                    <span class="inline-hint muted">{{ CONNECTIVITY_HINT }}</span>
                  </div>
                </el-form-item>
                <el-form-item
                  v-if="form.enable_sql_customize"
                  label="数据库账号"
                  :error="errors.db_username"
                >
                  <el-input v-model="form.db_username" placeholder="root" />
                </el-form-item>
                <el-form-item v-if="form.enable_sql_customize" label="数据库密码">
                  <el-input v-model="form.db_password" show-password placeholder="留空则写入空密码" />
                </el-form-item>
                <el-form-item
                  v-if="form.enable_sql_customize"
                  label="管理员账号"
                  :error="errors.admin_username"
                >
                  <el-input v-model="form.admin_username" placeholder="留空保持 admin" />
                  <span class="inline-hint muted">登录账号，同步登录页预填与审计字段</span>
                </el-form-item>
                <el-form-item
                  v-if="form.enable_sql_customize"
                  label="管理员昵称"
                  :error="errors.admin_nickname"
                >
                  <el-input v-model="form.admin_nickname" placeholder="留空保持 若依" />
                  <span class="inline-hint muted">系统内显示名，可填中文</span>
                </el-form-item>
                <el-form-item v-if="form.enable_security" label="清除演示账号">
                  <el-switch v-model="form.clean_demo_users" @change="onSwitchChange" />
                  <span class="inline-hint muted">删除 ry / ryadmin 等演示账号 SQL</span>
                </el-form-item>
                <el-form-item v-if="form.enable_sql_customize" label="清除 quartz 数据">
                  <el-switch v-model="form.clean_quartz" @change="onSwitchChange" />
                  <span class="inline-hint muted">删除 QRTZ_* 表和数据</span>
                </el-form-item>
              </div>
              <div class="detail-tip muted">
                <template v-if="form.enable_security && form.enable_sql_customize">
                  安全加固：自动关闭注册与 demo 模式，报告不显示新密码；SQL 定制：自动匹配 ry_*.sql
                  脚本替换库名（ry-vue/ry-cloud）与 admin 密码哈希。Cloud 写入 Nacos 数据源；分离版写入
                  application-dev/prod.yaml。需重导 ry_config*.sql / 重导业务库后才作用于已导入环境。
                </template>
                <template v-else-if="form.enable_security">
                  自动关闭注册与 demo 模式；报告不显示新密码。
                </template>
                <template v-else>
                  自动匹配 ry_*.sql 脚本，替换库名（ry-vue/ry-cloud）与 admin 密码哈希。Cloud 写入 Nacos
                  数据源；分离版写入 application-dev/prod.yaml。需重导 ry_config*.sql / 重导业务库后才作用于已导入环境。
                </template>
              </div>
            </div>
          </el-collapse-item>

          <!-- 微服务 Cloud：始终可见，不依赖 SQL/安全开关 -->
          <el-collapse-item v-if="isCloud" :name="SECTION.cloud">
            <template #title>
              <span class="section-title">微服务 Cloud</span>
              <el-badge v-if="sectionCounts.cloud > 0" :value="`已配置 ${sectionCounts.cloud}`" class="section-badge" type="primary" />
            </template>
            <div class="detail-panel">
              <div class="detail-grid">
                <el-form-item label="网关端口">
                  <el-input-number v-model="form.server_port" :min="1" :max="65535" />
                  <span class="inline-hint muted">即 server_port，Cloud 即使没开 Nginx/启动脚本也从此端口起排各服务</span>
                </el-form-item>
                <el-form-item label="裁剪微服务模块">
                  <el-select
                    v-model="form.remove_modules"
                    multiple
                    collapse-tags
                    collapse-tags-tooltip
                    placeholder="不裁剪则留空"
                    style="width: 100%"
                    @change="onSwitchChange"
                  >
                    <el-option label="代码生成 gen" value="gen" />
                    <el-option label="定时任务 job" value="job" />
                    <el-option label="文件服务 file" value="file" />
                    <el-option label="监控 monitor" value="monitor" />
                  </el-select>
                  <span class="inline-hint muted">不可裁 gateway / auth / system / common / api</span>
                </el-form-item>
                <el-form-item label="新增业务模块">
                  <el-select
                    v-model="form.new_modules"
                    multiple
                    filterable
                    allow-create
                    default-first-option
                    collapse-tags
                    collapse-tags-tooltip
                    placeholder="输入短名后回车，如 order"
                    style="width: 100%"
                    @change="onSwitchChange"
                  />
                  <span class="inline-hint muted">生成可启动空骨架（pom / 启动类 / Health / Nacos / 网关），不生成业务 CRUD</span>
                </el-form-item>
                <el-form-item label="自定义模块端口">
                  <el-switch v-model="form.enable_cloud_custom_ports" @change="onSwitchChange" />
                  <span class="inline-hint muted">关闭时从网关端口起按 gateway → auth → system → gen → job → file → monitor 依次 +1，已裁剪模块不占号</span>
                </el-form-item>
              </div>
              <!-- 批次 F：demoEnabled 三态 + Nacos 地址 / 命名空间 / 发布凭据 -->
              <div class="detail-grid">
                <el-form-item label="demo 模式开关">
                  <el-select v-model="demoEnabledSel" style="width: 100%">
                    <el-option label="不修改（保持官方）" value="" />
                    <el-option label="开启 demoEnabled" value="true" />
                    <el-option label="关闭 demoEnabled" value="false" />
                  </el-select>
                  <span class="inline-hint muted">写入 Nacos 配置的 ruoyi.demoEnabled</span>
                </el-form-item>
                <el-form-item label="Nacos 地址">
                  <el-input v-model="form.nacos_server_addr" placeholder="留空保持官方 127.0.0.1:8848" />
                  <span class="inline-hint muted">改写各服务 bootstrap.yml；docker-compose 不动</span>
                </el-form-item>
                <el-form-item label="Nacos 命名空间">
                  <el-input v-model="form.nacos_namespace" placeholder="留空不改动命名空间" />
                  <span class="inline-hint muted">命名空间 ID；官方 bootstrap 无此字段，非空才新增</span>
                </el-form-item>
                <el-form-item label="Nacos 账号">
                  <el-input v-model="form.nacos_username" placeholder="留空回退官方 nacos" />
                  <span class="inline-hint muted">仅用于工具向运行中的 Nacos 回填配置</span>
                </el-form-item>
                <el-form-item label="Nacos 密码">
                  <el-input v-model="form.nacos_password" show-password placeholder="留空回退官方 nacos" />
                  <span class="inline-hint muted">不写入产物文件与报告明文</span>
                </el-form-item>
              </div>
              <div v-if="!form.enable_cloud_custom_ports" class="cloud-port-preview">
                <div v-for="row in cloudPortPreview" :key="row.suffix" class="cloud-port-preview__item">
                  <span>{{ row.label }}</span>
                  <code>{{ row.port }}</code>
                </div>
              </div>
              <div v-else class="detail-grid">
                <el-form-item
                  v-for="mod in cloudCustomPortFields"
                  :key="mod.suffix"
                  :label="mod.label"
                  :error="errors[mod.key]"
                >
                  <el-input-number v-model="form[mod.key]" :min="0" :max="65535" />
                  <span class="inline-hint muted">0 / 空表示该模块仍自动</span>
                </el-form-item>
              </div>
              <div v-if="errors.cloud_ports" class="detail-tip" style="color: var(--el-color-danger)">{{ errors.cloud_ports }}</div>
              <div class="detail-tip muted">
                没填新数据库名：业务库 ry-cloud、配置库 ry-config 都不改。填了：业务库用该名，配置库用 `{库名}-config`。业务库名在「安全 &amp; SQL」里。裁剪会删目录、根 pom、Nacos 条目、网关路由、相关菜单。开发时双击 run.bat 后用方向键选择、空格勾选、回车启动；默认全选（与下方「启动脚本」生成的 jar start/stop 不是同一套）。根菜单会自动识别已生成的 `run-{短名}.bat` / `run-{短名}.sh`（排除 `run-ui`），无需手抄。
              </div>
            </div>
          </el-collapse-item>

          <!-- 项目结构 -->
          <el-collapse-item :name="SECTION.structure">
            <template #title>
              <span class="section-title">项目结构</span>
              <el-badge v-if="sectionCounts.structure > 0" :value="`已启用 ${sectionCounts.structure}`" class="section-badge" type="primary" />
            </template>
            <div class="switch-grid">
              <div v-if="!isDisabled('enable_frontend_split')" class="switch-item">
                <div class="switch-item__head">
                  <span class="switch-item__label">前后端分离</span>
                  <el-switch v-model="form.enable_frontend_split" @change="onSwitchChange" />
                </div>
                <div class="switch-item__hint muted">
                  {{ form.enable_frontend_split ? `前端将移至 ${form.new_module_prefix || 'demo'}-ui-frontend` : '前端目录拆出，与后端平级' }}
                </div>
              </div>
              <div class="switch-item">
                <div class="switch-item__head">
                  <span class="switch-item__label">AI 规范文件</span>
                  <el-switch v-model="form.enable_ai_rules" @change="onSwitchChange" />
                </div>
                <div class="switch-item__hint muted">按实际技术栈创建项目规则和协作文档</div>
              </div>
              <div class="switch-item">
                <div class="switch-item__head">
                  <span class="switch-item__label">子智能体注入</span>
                  <el-switch v-model="form.enable_sub_agents" @change="onSwitchChange" />
                </div>
                <div class="switch-item__hint muted">
                  向 AGENTS.md 追加可编辑的通用调度说明，独立于子代理安装
                </div>
              </div>
            </div>
            <div v-if="form.enable_ai_rules" class="detail-panel">
              <div class="detail-panel__bar">
                <strong>AI 开发环境</strong>
                <el-button size="small" type="primary" plain @click="setupAi">
                  <el-icon><MagicStick /></el-icon>一键初始化
                </el-button>
              </div>
              <el-checkbox-group v-model="form.ai_tools" :min="1" @change="onSwitchChange">
                <el-checkbox v-for="tool in aiTools" :key="tool.id" :value="tool.id">{{ tool.label }}</el-checkbox>
              </el-checkbox-group>
              <div class="detail-tip muted">
                将在输出项目中创建 {{ aiTools.filter(t => form.ai_tools.includes(t.id)).map(t => t.file).join('、') }}，保留已有同名文件。
              </div>
              <el-checkbox v-model="form.ai_agents" :disabled="!supportsAgents" @change="onSwitchChange">
                安装所选工具的项目级子代理
              </el-checkbox>
              <el-checkbox v-model="form.ai_docs" @change="onSwitchChange">
                生成架构、开发、数据库和 API 文档
              </el-checkbox>
              <div class="detail-tip muted">
                一键初始化会为所选工具启用全部可用选项，在执行改造时写入。Cursor 和 Copilot 仅生成规则，子代理沿用仓库的模型配置。
              </div>
            </div>
            <div v-if="form.enable_sub_agents" class="detail-panel">
              <div class="detail-panel__bar">
                <span class="muted">说明预览（由 <code>agents/ 下的 Markdown 和 TOML</code> 的 name/description 生成，可直接修改，注入到 AGENTS.md）</span>
                <el-button size="small" :loading="subAgentsLoading" @click="regenerateSubAgents">
                  <el-icon><MagicStick /></el-icon>
                  重新扫描生成
                </el-button>
              </div>
              <el-input
                v-model="form.sub_agents_description"
                type="textarea"
                :rows="14"
                resize="vertical"
                class="mono-input"
                placeholder="打开开关后会自动扫描 agents/ 填入；也可点上方按钮重新生成。"
              />
            </div>
          </el-collapse-item>

          <!-- 对象存储 OSS -->
          <el-collapse-item :name="SECTION.oss">
            <template #title>
              <span class="section-title">对象存储 OSS</span>
              <el-badge v-if="sectionCounts.oss > 0" value="已启用" class="section-badge" type="primary" />
            </template>
            <div class="switch-grid">
              <div class="switch-item">
                <div class="switch-item__head">
                  <span class="switch-item__label">引入 OSS</span>
                  <el-switch v-model="form.enable_oss" @change="onSwitchChange" />
                </div>
                <div class="switch-item__hint muted">注入 SDK + 配置类 + 独立上传接口（分离版 /common/oss/upload，Cloud /system/oss/upload）</div>
              </div>
            </div>
            <div v-if="form.enable_oss" class="detail-panel">
              <el-form-item label="云厂商">
                <el-radio-group v-model="form.oss_provider">
                  <el-radio value="aliyun">阿里云 OSS</el-radio>
                  <el-radio value="tencent">腾讯云 COS</el-radio>
                  <el-radio value="minio">MinIO</el-radio>
                  <el-radio value="qiniu">七牛云 Kodo</el-radio>
                </el-radio-group>
              </el-form-item>
              <div class="detail-grid">
                <el-form-item label="Endpoint">
                  <div class="conn-test">
                    <el-input v-model="form.oss_endpoint" :placeholder="form.oss_provider === 'minio' ? 'http://localhost:9000' : '如 oss-cn-hangzhou.aliyuncs.com'" />
                    <el-button
                      size="small"
                      :loading="connectivityLoading.oss"
                      @click="testOssConnectivity"
                    >测试连通</el-button>
                    <span class="inline-hint muted">{{ CONNECTIVITY_HINT }}</span>
                  </div>
                </el-form-item>
                <el-form-item label="Bucket">
                  <el-input v-model="form.oss_bucket" placeholder="bucket 名称" />
                </el-form-item>
                <el-form-item label="AccessKey">
                  <el-input v-model="form.oss_access_key" placeholder="accessKey" />
                </el-form-item>
                <el-form-item label="SecretKey">
                  <el-input v-model="form.oss_secret_key" show-password placeholder="secretKey" />
                </el-form-item>
                <el-form-item label="自定义域名" class="notify-row">
                  <el-input v-model="form.oss_custom_domain" placeholder="CDN 域名，留空用默认域名" />
                </el-form-item>
              </div>
              <div class="detail-tip muted">
                将新增独立上传接口（分离版 /common/oss/upload，Cloud /system/oss/upload），不改动若依原有本地上传逻辑。
              </div>
            </div>
          </el-collapse-item>

          <!-- 增强件：微信登录后端 / 短信 / 滑块 / AES -->
          <el-collapse-item v-if="!isDisabled('enable_sms_login')" :name="SECTION.enhance">
            <template #title>
              <span class="section-title">增强件</span>
              <el-badge v-if="sectionCounts.enhance > 0" :value="`已启用 ${sectionCounts.enhance}`" class="section-badge" type="primary" />
            </template>
            <div
              v-if="!isDisabled('enable_uniapp') && form.enable_uniapp"
              class="detail-tip muted"
              style="margin-bottom: 8px"
            >
              微信小程序登录后端跟随「生成 UniApp」：生成 AppAuthController（jscode2session + Token），分离版放行 /app/{前缀}/auth/wechat-login，Cloud 为 /system/app/{前缀}/auth/wechat-login。
            </div>
            <div class="switch-grid">
              <div class="switch-item">
                <div class="switch-item__head">
                  <span class="switch-item__label">短信登录</span>
                  <el-switch v-model="form.enable_sms_login" @change="onSwitchChange" />
                </div>
                <div class="switch-item__hint muted">
                  POST /smsCode、/smsLogin；发码前须过图形验证码<span v-if="form.enable_captcha_slider">（当前为滑块 /captcha/check）</span>
                </div>
              </div>
              <div class="switch-item">
                <div class="switch-item__head">
                  <span class="switch-item__label">邮件发送</span>
                  <el-switch v-model="form.enable_mail" @change="onMailSwitchChange" />
                </div>
                <div class="switch-item__hint muted">Spring Mail + MailService（simple / html），配置写入 {{ form.new_module_prefix || 'demo' }}.mail</div>
              </div>
              <div class="switch-item">
                <div class="switch-item__head">
                  <span class="switch-item__label">邮箱验证码登录</span>
                  <el-switch v-model="form.enable_email_login" :disabled="!form.enable_mail" @change="onSwitchChange" />
                </div>
                <div class="switch-item__hint muted">
                  POST /emailCode、/emailLogin；依赖邮件发送，登录页复用验证码 tab（含 @ 走邮箱）
                </div>
              </div>
              <div class="switch-item">
                <div class="switch-item__head">
                  <span class="switch-item__label">滑块验证码</span>
                  <el-switch v-model="form.enable_captcha_slider" @change="onSwitchChange" />
                </div>
                <div class="switch-item__hint muted">AJ-Captcha /captcha/get、/captcha/check；保留原图形验证码接口</div>
              </div>
              <div class="switch-item">
                <div class="switch-item__head">
                  <span class="switch-item__label">接口 AES 加密</span>
                  <el-switch v-model="form.enable_api_encrypt" @change="onSwitchChange" />
                </div>
                <div class="switch-item__hint muted">AES/ECB/PKCS5Padding 传输加密</div>
              </div>
            </div>
            <div v-if="form.enable_sms_login" class="detail-panel">
              <div v-if="form.enable_api_encrypt" class="detail-panel__bar">短信登录</div>
              <el-form-item label="短信厂商">
                <el-radio-group v-model="form.sms_provider">
                  <el-radio value="aliyun">阿里云</el-radio>
                  <el-radio value="tencent">腾讯云</el-radio>
                </el-radio-group>
              </el-form-item>
              <div class="detail-grid">
                <el-form-item label="短信签名">
                  <el-input v-model="form.sms_sign_name" placeholder="签名" />
                </el-form-item>
                <el-form-item label="AccessKey">
                  <el-input v-model="form.sms_access_key" placeholder="AK" />
                </el-form-item>
                <el-form-item label="SecretKey">
                  <el-input v-model="form.sms_secret_key" show-password placeholder="SK，不会写入报告明文" />
                </el-form-item>
                <el-form-item label="模板 CODE">
                  <el-input v-model="form.sms_template_code" placeholder="阿里 TemplateCode / 腾讯 TemplateId" />
                </el-form-item>
                <el-form-item v-if="form.sms_provider === 'tencent'" label="SdkAppId">
                  <el-input v-model="form.sms_sdk_app_id" placeholder="腾讯云短信 SdkAppId" />
                </el-form-item>
                <el-form-item label="有效期(分钟)">
                  <el-input-number v-model="form.sms_code_expire_minutes" :min="1" :max="30" />
                </el-form-item>
                <el-form-item label="日限额/号">
                  <el-input-number v-model="form.sms_daily_limit_per_phone" :min="1" :max="100" />
                </el-form-item>
              </div>
            </div>
            <div v-if="form.enable_mail" class="detail-panel">
              <div class="detail-panel__bar">邮件发送</div>
              <div class="detail-grid">
                <el-form-item label="SMTP 服务器">
                  <el-input v-model="form.mail_host" placeholder="smtp.qq.com / smtp.163.com / smtp.exmail.qq.com" />
                </el-form-item>
                <el-form-item label="端口">
                  <div class="conn-test">
                    <el-input-number v-model="form.mail_port" :min="1" :max="65535" />
                    <el-button
                      size="small"
                      :loading="connectivityLoading.mail"
                      @click="testMailConnectivity"
                    >测试连通</el-button>
                    <span class="inline-hint muted">{{ CONNECTIVITY_HINT }}</span>
                  </div>
                </el-form-item>
                <el-form-item label="SMTP 账号">
                  <el-input v-model="form.mail_username" placeholder="发信邮箱账号" />
                </el-form-item>
                <el-form-item label="授权码/密码">
                  <el-input v-model="form.mail_password" show-password placeholder="授权码，不会写入报告明文" />
                </el-form-item>
                <el-form-item label="发件人地址">
                  <el-input v-model="form.mail_from" placeholder="留空则取 SMTP 账号" />
                </el-form-item>
                <el-form-item label="发件人名称">
                  <el-input v-model="form.mail_from_name" placeholder="留空则取系统名称" />
                </el-form-item>
                <el-form-item v-if="form.enable_email_login" label="有效期(分钟)">
                  <el-input-number v-model="form.email_code_expire_minutes" :min="1" :max="30" />
                </el-form-item>
                <el-form-item v-if="form.enable_email_login" label="日限额/邮箱">
                  <el-input-number v-model="form.email_daily_limit" :min="1" :max="100" />
                </el-form-item>
              </div>
              <div class="detail-tip muted">465 走 SSL，587 走 STARTTLS，其余端口按明文提交（内网自建邮件服务）。工具离线运行，不做 SMTP 连通性测试，请自行确认授权码有效。</div>
            </div>
            <div v-if="form.enable_api_encrypt" class="detail-panel">
              <div v-if="form.enable_sms_login || form.enable_mail" class="detail-panel__bar">接口 AES 加密</div>
              <el-form-item label="AES 密钥">
                <el-input v-model="form.aes_secret" show-password placeholder="16 字符，留空则执行时随机生成">
                  <template #append>
                    <el-button @click="form.aes_secret = generateAesSecret()">随机生成</el-button>
                  </template>
                </el-input>
              </el-form-item>
              <div class="detail-tip muted">须为 16 字节可打印字符（AES-128）。不要使用 JWT 那种超长 Base64。登录、验证码、短信、微信登录等公开接口不加密。前端密钥随包分发，属传输混淆级，不能替代 HTTPS。</div>
            </div>
          </el-collapse-item>

          <!-- JWT & 代码生成器 -->
          <el-collapse-item :name="SECTION.jwt">
            <template #title>
              <span class="section-title">JWT &amp; 代码生成器</span>
              <el-badge v-if="sectionCounts.jwt > 0" :value="`已启用 ${sectionCounts.jwt}`" class="section-badge" type="primary" />
            </template>
            <div class="switch-grid">
              <div class="switch-item">
                <div class="switch-item__head">
                  <span class="switch-item__label">JWT 定制</span>
                  <el-switch v-model="form.enable_jwt" @change="onSwitchChange" />
                </div>
                <div class="switch-item__hint muted">替换若依默认公开的 token secret + 有效期</div>
              </div>
              <div class="switch-item">
                <div class="switch-item__head">
                  <span class="switch-item__label">代码生成器配置</span>
                  <el-switch v-model="form.enable_generator_config" @change="onSwitchChange" />
                </div>
                <div class="switch-item__hint muted">作者名、生成包名、表前缀、Vue3 模板</div>
              </div>
            </div>

            <div v-if="form.enable_jwt" class="detail-panel">
              <div class="detail-grid">
                <el-form-item label="JWT Secret">
                  <el-input v-model="form.jwt_secret" show-password placeholder="留空则执行时随机生成强密钥">
                    <template #append>
                      <el-button @click="form.jwt_secret = generateRandomSecret()">随机生成</el-button>
                    </template>
                  </el-input>
                </el-form-item>
                <el-form-item label="Token 有效期">
                  <el-input-number v-model="form.jwt_expire_minutes" :min="1" :max="10080" />
                  <span class="inline-hint muted">分钟（默认 30）</span>
                </el-form-item>
              </div>
            </div>

            <div v-if="form.enable_generator_config" class="detail-panel">
              <div class="detail-grid">
                <el-form-item label="作者名">
                  <el-input v-model="form.generator_author" placeholder="留空保留默认 ruoyi" />
                </el-form-item>
                <el-form-item label="表前缀">
                  <el-input v-model="form.generator_table_prefix" placeholder="如 sys_, 逗号分隔" />
                </el-form-item>
                <el-form-item label="生成包名" class="notify-row">
                  <el-input :model-value="form.new_package" disabled />
                  <span class="inline-hint muted">联动新包名</span>
                </el-form-item>
              </div>
              <div class="detail-grid">
                <el-form-item label="Vue3 模板升级">
                  <el-switch v-model="form.generator_vue3" @change="onSwitchChange" />
                  <span class="inline-hint muted">将生成器前端模板改为 Element Plus（Vue3）语法</span>
                </el-form-item>
              </div>
            </div>
          </el-collapse-item>

          <!-- 部署 -->
          <el-collapse-item :name="SECTION.deploy">
            <template #title>
              <span class="section-title">部署</span>
              <el-badge v-if="sectionCounts.deploy > 0" :value="`已启用 ${sectionCounts.deploy}`" class="section-badge" type="primary" />
            </template>
            <div class="switch-grid">
              <div v-if="!isDisabled('enable_nginx_config')" class="switch-item">
                <div class="switch-item__head">
                  <span class="switch-item__label">Nginx 配置</span>
                  <el-switch v-model="form.enable_nginx_config" @change="onSwitchChange" />
                </div>
                <div class="switch-item__hint muted">生成反向代理配置（前端静态托管 + /prod-api 反代后端）</div>
              </div>
              <div class="switch-item">
                <div class="switch-item__head">
                  <span class="switch-item__label">启动脚本</span>
                  <el-switch v-model="form.enable_startup_scripts" @change="onSwitchChange" />
                </div>
                <div class="switch-item__hint muted">
                  <template v-if="isCloud">按 gateway → auth → system 顺序启动/停止，需先起 Nacos；并生成 Cloud 多 jar 打包脚本</template>
                  <template v-else>start/stop 脚本 + build 一键打包脚本（.sh + .bat），端口与 Nginx 共用</template>
                </div>
              </div>
            </div>

            <!-- 批次 F：上传物理路径（独立于 Nginx / 启动脚本，始终可配；留空 = 不改） -->
            <div class="detail-grid" style="margin-top: 12px">
              <el-form-item label="上传物理路径" :error="errors.upload_path" class="notify-row">
                <div class="output-dir-row">
                  <el-input v-model="form.upload_path" :placeholder="isCloud ? '如 D:/data/upload 或 /home/app/upload，留空不改' : '如 D:/data/upload，留空不改（需开启重构配置文件）'" />
                  <el-button @click="chooseUploadPath">选择</el-button>
                </div>
                <span class="inline-hint muted">
                  {{ isCloud ? '写入 Nacos 的 ruoyi.profile 与 file 服务的 file.path' : '写入 application.yaml 的 ruoyi.profile；反斜杠自动转为正斜杠' }}
                </span>
              </el-form-item>
            </div>

            <div v-if="form.enable_nginx_config || form.enable_startup_scripts" class="detail-panel">
              <div class="detail-grid">
                <el-form-item :label="isCloud ? '网关端口' : '后端端口'">
                  <el-input-number v-model="form.server_port" :min="1" :max="65535" />
                  <span class="inline-hint muted">{{ isCloud ? '与上方微服务 Cloud 同一字段，网关监听端口（Nginx 反代目标）' : 'jar 监听端口（Nginx 反代目标 + 脚本停止端口）' }}</span>
                </el-form-item>
                <el-form-item label="对外域名">
                  <el-input v-model="form.server_name" placeholder="留空用 localhost，如 demo.example.com" />
                </el-form-item>
              </div>
              <div v-if="form.enable_nginx_config" class="detail-grid">
                <el-form-item label="启用 HTTPS" class="notify-row">
                  <el-switch v-model="form.use_https" @change="onSwitchChange" />
                  <span class="inline-hint muted">生成证书占位段（需自行替换正式证书）</span>
                </el-form-item>
              </div>
              <div class="detail-tip muted">
                <template v-if="isCloud && form.enable_startup_scripts">
                  开启启动脚本时生成 Cloud 多服务 start/stop（gateway→auth→system→其余，先检查 Nacos 8848），以及 Cloud 多 jar 打包脚本，不是分离版的 *-admin.jar。输出到 output_dir/scripts/ 与项目根目录。
                </template>
                <template v-else>
                  输出到 output_dir/nginx/（配置）和 output_dir/scripts/（脚本）。
                </template>
              </div>
            </div>
          </el-collapse-item>

          <!-- 小程序信息 + 微信支付（仅开启 UniApp 时才有内容） -->
          <el-collapse-item v-if="form.enable_uniapp" :name="SECTION.uniapp">
            <template #title>
              <span class="section-title">小程序信息 + 微信支付</span>
              <el-badge v-if="sectionCounts.uniapp > 0" value="已启用" class="section-badge" type="primary" />
            </template>
            <div class="detail-grid">
              <el-form-item label="小程序 AppID">
                <el-input v-model="form.wx_appid" placeholder="如 wx1234567890abcdef" />
              </el-form-item>
              <el-form-item label="小程序 AppSecret">
                <el-input v-model="form.wx_appsecret" show-password placeholder="小程序密钥" />
              </el-form-item>
            </div>

            <div class="detail-grid">
              <el-form-item label="引入微信支付">
                <el-switch v-model="form.pay_included" @change="onSwitchChange" />
                <span class="inline-hint muted">生成 wechat.pay 配置块、注入官方 SDK 依赖与配置类</span>
              </el-form-item>
              <el-form-item label="开启微信支付">
                <el-switch v-model="form.pay_enabled" :disabled="!form.pay_included" @change="onSwitchChange" />
                <span class="inline-hint muted">对应 yml 的 enabled 字段</span>
              </el-form-item>
            </div>

            <template v-if="form.pay_included">
              <el-form-item label="支付模式" class="pay-mode-row">
                <el-radio-group v-model="form.pay_mode">
                  <el-radio value="public-key">公钥模式（V3，推荐）</el-radio>
                  <el-radio value="certificate">平台证书模式（V3）</el-radio>
                  <el-radio value="v2">V2 旧模式</el-radio>
                </el-radio-group>
              </el-form-item>

              <div class="detail-grid">
                <el-form-item label="商户号">
                  <el-input v-model="form.pay_mch_id" placeholder="如 1900000109" />
                </el-form-item>
                <el-form-item v-if="form.pay_mode !== 'v2'" label="商户证书序列号">
                  <el-input v-model="form.pay_mch_serial_no" placeholder="merchantSerialNumber" />
                </el-form-item>
                <el-form-item v-if="form.pay_mode !== 'v2'" label="API V3 密钥">
                  <el-input v-model="form.pay_api_v3_key" show-password placeholder="32 位 APIv3 密钥" />
                </el-form-item>
                <el-form-item v-if="form.pay_mode !== 'v2'" label="商户 API 私钥路径">
                  <el-input v-model="form.pay_private_key_path" placeholder="classpath:cert/apiclient_key.pem" />
                </el-form-item>
                <el-form-item v-if="form.pay_mode === 'public-key'" label="平台公钥 ID">
                  <el-input v-model="form.pay_public_key_id" placeholder="如 PUB_KEY_ID_xxxx" />
                </el-form-item>
                <el-form-item v-if="form.pay_mode === 'public-key'" label="平台公钥路径">
                  <el-input v-model="form.pay_public_key_path" placeholder="classpath:cert/wxp_pub.pem" />
                </el-form-item>
                <el-form-item v-if="form.pay_mode === 'v2'" label="API V2 密钥">
                  <el-input v-model="form.pay_api_key" show-password placeholder="32 位 APIv2 密钥" />
                </el-form-item>
                <el-form-item v-if="form.pay_mode === 'v2'" label="商户证书路径">
                  <el-input v-model="form.pay_cert_path" placeholder="classpath:cert/apiclient_cert.p12" />
                </el-form-item>
                <el-form-item label="支付回调地址" class="notify-row">
                  <el-input v-model="form.pay_notify_url" placeholder="https://your-domain.com/app/xxx/payment/wechat/notify" />
                  <span class="inline-hint muted">dev/prod 共用；留空时 prod 用默认域名占位</span>
                </el-form-item>
              </div>
            </template>
          </el-collapse-item>
        </el-collapse>
      </el-form>

      <!-- 历史记录对话框 -->
      <el-dialog v-model="historyDialogVisible" title="改造历史记录" width="560px">
        <p class="muted">历史记录已清除密码和密钥，应用后请重新填写。</p>
        <div v-if="profilesStore.profiles.length === 0" class="muted">暂无历史记录（执行成功且配置有变化时才会新增一条）</div>
        <el-table v-else :data="profilesStore.profiles" size="small" max-height="360">
          <el-table-column prop="name" label="配置" min-width="220" />
          <el-table-column label="操作" width="160" fixed="right">
            <template #default="{ row }">
              <el-button size="small" link type="primary" @click="applyHistory(row as ProfileEntry)">应用</el-button>
              <el-button size="small" link type="danger" @click="removeHistory(row.id)">删除</el-button>
            </template>
          </el-table-column>
        </el-table>
        <template v-if="profilesStore.profiles.length > 0">
          <div style="margin-top:8px;text-align:right">
            <el-button size="small" link type="danger" @click="profilesStore.clearHistory()">清空全部</el-button>
          </div>
        </template>
      </el-dialog>
    </div>
    </div>

    <div class="actions">
      <el-button @click="back">上一步</el-button>
      <el-button type="primary" :disabled="!valid" @click="goPreview">下一步：预览</el-button>
    </div>
  </div>
</template>

<style scoped>
.param-config {
  display: flex;
  flex-direction: column;
  height: 100%;
  min-height: 0;
  overflow: hidden;
}
.param-config__body {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  padding-bottom: 8px;
}
.toolbar {
  display: flex;
  gap: 8px;
  margin-bottom: 12px;
  align-items: center;
}
.hint {
  margin-left: 12px;
  font-size: 12.5px;
}
.output-dir-row {
  display: flex;
  gap: 8px;
  align-items: center;
}
.output-dir-row .el-input {
  flex: 1;
}
.actions {
  display: flex;
  justify-content: flex-end;
  gap: 12px;
  flex-shrink: 0;
  margin-top: 0;
  padding: 12px 0 0;
  background: var(--rf-bg);
  border-top: 1px solid var(--rf-card-border);
}

/* 预设下拉菜单项 */
.preset-item {
  display: flex;
  align-items: flex-start;
  gap: 8px;
  padding: 4px 0;
}
.preset-item__icon {
  font-size: 18px;
  line-height: 1.4;
}
.preset-item__text {
  display: flex;
  flex-direction: column;
}
.preset-item__name {
  font-size: 14px;
  color: #303133;
  line-height: 1.4;
}
.preset-item__desc {
  font-size: 12px;
  color: #909399;
  line-height: 1.4;
  margin-top: 2px;
  max-width: 320px;
}

/* 预设状态提示横幅 */
.preset-banner {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 8px 14px;
  margin-bottom: 12px;
  background: #ecf5ff;
  border: 1px solid #d9ecff;
  border-radius: 6px;
  font-size: 13px;
  color: #303133;
}
.preset-banner--custom {
  background: #fdf6ec;
  border-color: #faecd8;
}
.preset-banner__hint {
  margin-left: 8px;
  font-size: 12px;
  color: #909399;
}

/* 折叠面板 */
.config-collapse {
  border: none;
}
.config-collapse :deep(.el-collapse-item__header) {
  font-size: 15px;
  font-weight: 600;
  color: #303133;
  background: #f7f8fa;
  border-radius: 6px;
  padding: 0 14px;
  margin-bottom: 4px;
  border: 1px solid #eef1f5;
  height: 44px;
  line-height: 44px;
}
.config-collapse :deep(.el-collapse-item__header:hover) {
  background: #f2f4f8;
}
.config-collapse :deep(.el-collapse-item__wrap) {
  border: none;
}
.config-collapse :deep(.el-collapse-item__content) {
  padding: 16px 0 8px;
}
.section-title {
  margin-right: 10px;
}
.section-badge {
  margin-left: 4px;
}
.section-badge :deep(.el-badge__content) {
  font-weight: normal;
  font-size: 11px;
}

/* 改造开关：两列网格，紧凑排列 */
.switch-grid {
  display: grid;
  grid-template-columns: repeat(2, 1fr);
  gap: 10px 16px;
}
.switch-item {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 8px 12px;
  background: #f7f8fa;
  border: 1px solid transparent;
  border-radius: 6px;
  transition:
    background 0.2s ease,
    border-color 0.2s ease;
}
.switch-item:hover {
  background: #f2f4f8;
  border-color: #e8ecf1;
}
.switch-item__head {
  display: flex;
  align-items: center;
  justify-content: space-between;
}
.switch-item__label {
  font-size: 14px;
  color: #303133;
}
.switch-item__hint {
  font-size: 12px;
  line-height: 1.5;
}
/* 替换后台 UI：占满两列，下面挂卡片选型 */
.switch-item--wide {
  grid-column: 1 / -1;
}

/* 详情面板：分区开关开启后展开的嵌套表单 */
.detail-panel {
  margin-top: 12px;
  padding: 12px 20px 4px;
  background: #f7f8fa;
  border: 1px solid #eef1f5;
  border-radius: 6px;
}
.detail-panel__bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: 10px;
  font-size: 12px;
  line-height: 1.6;
}
.detail-panel__bar code {
  padding: 1px 5px;
  background: #fff;
  border: 1px solid #e6e8eb;
  border-radius: 3px;
  font-size: 12px;
}
.mono-input :deep(.el-textarea__inner) {
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  font-size: 12.5px;
  line-height: 1.6;
}
.switch-item__hint code {
  padding: 1px 5px;
  background: #fff;
  border: 1px solid #e6e8eb;
  border-radius: 3px;
  font-size: 12px;
}
.cloud-port-preview {
  display: grid;
  grid-template-columns: repeat(2, 1fr);
  gap: 8px 24px;
  margin: 4px 0 12px;
  padding: 10px 12px;
  background: #fff;
  border: 1px solid #eef1f5;
  border-radius: 6px;
}
.cloud-port-preview__item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  font-size: 13px;
  color: #606266;
}
.cloud-port-preview__item code {
  padding: 1px 6px;
  background: #f5f7fa;
  border: 1px solid #e6e8eb;
  border-radius: 3px;
  font-size: 13px;
  color: #303133;
}
.detail-grid {
  display: grid;
  grid-template-columns: repeat(2, 1fr);
  gap: 0 24px;
}
.detail-grid .el-form-item {
  margin-bottom: 14px;
}
.detail-panel .pay-mode-row {
  margin-bottom: 14px;
}
.detail-panel .notify-row {
  grid-column: 1 / -1;
}
.detail-tip {
  margin: 6px 0 10px;
  font-size: 12px;
  line-height: 1.6;
}
.inline-hint {
  margin-left: 12px;
  font-size: 12px;
}
/* ===== 外部服务连通性自检：输入框 + 测试连通按钮同行排列 ===== */
.conn-test {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 4px 8px;
  width: 100%;
}
.conn-test .el-input,
.conn-test .el-input-number {
  flex: 1;
  min-width: 120px;
}
.conn-test .el-button {
  flex-shrink: 0;
}

/* ===== 后台 UI 卡片选型 + 预览 ===== */
.ui-picker {
  margin-top: 10px;
  display: flex;
  flex-direction: column;
  gap: 12px;
}
.ui-cards {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(240px, 1fr));
  gap: 12px;
}
.ui-card {
  display: flex;
  flex-direction: column;
  text-align: left;
  padding: 0;
  border: 2px solid #e4e7ed;
  border-radius: 8px;
  background: #fff;
  cursor: pointer;
  overflow: hidden;
  transition:
    border-color 0.15s ease,
    box-shadow 0.15s ease;
}
.ui-card:hover {
  border-color: #a0cfff;
}
.ui-card--active {
  border-color: var(--el-color-primary);
  box-shadow: 0 0 0 1px var(--el-color-primary-light-5);
}
.ui-card__cover {
  position: relative;
  height: 132px;
  background: #eef1f6;
  overflow: hidden;
}
.ui-card__cover img {
  width: 100%;
  height: 100%;
  object-fit: cover;
  display: block;
}
.ui-card__badge {
  position: absolute;
  top: 8px;
  right: 8px;
  padding: 2px 8px;
  border-radius: 10px;
  background: var(--el-color-primary);
  color: #fff;
  font-size: 11px;
  line-height: 1.5;
}
.ui-card__body {
  padding: 10px 12px 12px;
}
.ui-card__title {
  font-size: 14px;
  font-weight: 600;
  color: #303133;
}
.ui-card__stack {
  margin-top: 2px;
  font-size: 11px;
  color: #909399;
}
.ui-card__desc {
  margin-top: 6px;
  font-size: 12px;
  line-height: 1.5;
  color: #606266;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}
.ui-sync {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 8px 16px;
  font-size: 12px;
  line-height: 1.5;
}
</style>
