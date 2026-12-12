// 项目状态管理：跨页面共享当前选中的项目、识别结果、改造参数、预览/执行结果、日志

import { defineStore } from 'pinia'
import { hasSecrets, withoutSecrets } from './privacy'
import { computed, ref, watch } from 'vue'
import type {
  CustomizeParams,
  ExecuteResponse,
  PreviewResponse,
  ProjectInfo,
  SourceVersionInfo
} from '@/types'

export type LogLevel = 'INFO' | 'WARN' | 'ERROR' | 'SUCCESS' | 'SKIP'

export interface LogEntry {
  level: LogLevel
  message: string
  time: string
}

// ===== 向导进度持久化 =====
// 页面意外 reload（如 Vite 依赖预构建 full-reload、HMR 重启）会清空内存状态，
// 导致 maxStep 归零、导航守卫把用户弹回首页。这里把核心流程状态持久化到
// localStorage，reload 后恢复，进度不丢失。
const STORAGE_KEY = 'rf-project-state-v1'
const STORAGE_VERSION = 1

interface ProjectPersistedState {
  rootPath: string
  projectInfo: ProjectInfo | null
  params: CustomizeParams | null
  preview: PreviewResponse | null
  executeResult: ExecuteResponse | null
  sourceType: 'directory' | 'zip'
  zipPath: string
  downloadedZip: boolean
  extractRoot: string
  outputDir: string
  /** 官方拉取记录的源码版本信息（本地项目为 null） */
  sourceVersionInfo: SourceVersionInfo | null
}

function safeState(state: ProjectPersistedState): ProjectPersistedState {
  const params = state.params ? withoutSecrets(state.params) : null
  if (params) params.enable_patch = false
  // 清除密钥后必须重新确认参数，避免刷新直接执行空口令配置。
  const needsReview = state.params && (hasSecrets(state.params) || state.params.enable_patch)
  return {
    ...state, params,
    preview: needsReview ? null : state.preview,
    executeResult: state.executeResult?.status ? state.executeResult : null
  }
}

function loadPersistedState(): ProjectPersistedState | null {
  try {
    const raw = localStorage.getItem(STORAGE_KEY)
    if (!raw) return null
    const parsed = JSON.parse(raw)
    if (!parsed || parsed.version !== STORAGE_VERSION || !parsed.state) return null
    const state = safeState(parsed.state)
    localStorage.setItem(STORAGE_KEY, JSON.stringify({ version: STORAGE_VERSION, state }))
    return state
  } catch {
    return null
  }
}

const persisted = loadPersistedState()

export const useProjectStore = defineStore('project', () => {
  /** 当前选中的项目根路径（识别用的临时路径） */
  const rootPath = ref<string>(persisted?.rootPath ?? '')
  /** 当前识别结果 */
  const projectInfo = ref<ProjectInfo | null>(persisted?.projectInfo ?? null)
  /** 执行日志（不持久化，属于会话级内容） */
  const logs = ref<LogEntry[]>([])
  /** 改造参数 */
  const params = ref<CustomizeParams | null>(persisted?.params ?? null)
  /** 预览响应（任务列表 + 汇总） */
  const preview = ref<PreviewResponse | null>(persisted?.preview ?? null)
  /** 执行结果 */
  const executeResult = ref<ExecuteResponse | null>(persisted?.executeResult ?? null)
  /** 来源类型：directory 或 zip */
  const sourceType = ref<'directory' | 'zip'>(persisted?.sourceType ?? 'directory')
  /** zip 文件的原始路径（仅 zip 模式） */
  const downloadedZip = ref(persisted?.downloadedZip ?? false)
  const zipPath = ref<string>(persisted?.zipPath ?? '')
  /** zip 解压的临时根目录（仅 zip 模式，清理时使用） */
  const extractRoot = ref<string>(persisted?.extractRoot ?? '')
  /** 用户选择的最终输出目录 */
  const outputDir = ref<string>(persisted?.outputDir ?? '')
  /** 官方拉取记录的源码版本信息（来源仓库、tag/分支、SHA、Boot/Java 版本）；本地项目为 null */
  const sourceVersionInfo = ref<SourceVersionInfo | null>(
    persisted?.sourceVersionInfo ?? null
  )
  /**
   * 改造是否正在后台执行（会话级，不持久化）。
   * Execute.vue 的 run() 开始时置位、finally 清除；执行期间从侧边栏离开再返回
   * 执行页时不重复触发改造，仅恢复进度监听。刷新窗口会丢失该内存状态，
   * 由后端 run_transform 的进程内在途互斥兜底（重复触发立即报错，不会并发改造）。
   */
  const executing = ref(false)
  const requiresReview = ref(!!persisted?.params && !persisted.preview && !persisted.executeResult)

  // 状态变化时写回 localStorage；resetFlow 清空状态也会同步清空持久化。
  // 静默失败：localStorage 不可用（满/禁用）不阻断主流程。
  watch(
    () => ({
      rootPath: rootPath.value,
      projectInfo: projectInfo.value,
      params: params.value,
      preview: preview.value,
      executeResult: executeResult.value,
      sourceType: sourceType.value,
      zipPath: zipPath.value,
      downloadedZip: downloadedZip.value,
      extractRoot: extractRoot.value,
      outputDir: outputDir.value,
      sourceVersionInfo: sourceVersionInfo.value
    }),
    (state) => {
      try {
        localStorage.setItem(
          STORAGE_KEY,
          JSON.stringify({ version: STORAGE_VERSION, state: safeState(state) })
        )
      } catch {
        // ignore
      }
    },
    { deep: true }
  )

  /**
   * 向导已解锁到的最远步骤序号（0=首页,1=识别,2=配置,3=预览,4=执行,5=报告）。
   * 由实际状态派生，不手动递增，避免与真实数据不同步：
   *   选了项目 → 1；识别通过 → 2；填了参数 → 3；预览成功 → 4；执行完成 → 5。
   */
  const maxStep = computed(() => {
    const recognized = projectInfo.value?.confidence.recognized ?? false
    if (executeResult.value) return 5
    if (preview.value?.success) return 4
    if (params.value && recognized && !requiresReview.value) return 3
    if (recognized) return 2
    if (rootPath.value) return 1
    return 0
  })

  /** 追加一条日志 */
  function log(message: string, level: LogLevel = 'INFO') {
    const time = new Date().toLocaleTimeString('zh-CN', { hour12: false })
    logs.value.push({ level, message, time })
  }

  /** 清空日志 */
  function clearLogs() {
    logs.value = []
  }

  /** 设置当前项目路径 */
  function setRootPath(path: string) {
    rootPath.value = path
  }

  /** 设置识别结果 */
  function setProjectInfo(info: ProjectInfo | null) {
    projectInfo.value = info
  }

  /** 重置向导进度（重新选择项目时调用） */
  function resetFlow() {
    projectInfo.value = null
    params.value = null
    preview.value = null
    executeResult.value = null
    sourceType.value = 'directory'
    zipPath.value = ''
    downloadedZip.value = false
    extractRoot.value = ''
    outputDir.value = ''
    sourceVersionInfo.value = null
  }

  /**
   * 设置改造参数（参数配置页点击下一步时调用）。
   * 参数重新提交后，旧的执行结果与当前参数不匹配，立即失效：
   * 清除 executeResult 后 maxStep 随之回退到预览阶段（4），执行页不再展示旧结果，
   * 会按新参数重新执行；持久化 watch 会同步清掉 localStorage 里的旧结果。
   */
  function setParams(p: CustomizeParams) {
    requiresReview.value = false
    params.value = p
    preview.value = null
    executeResult.value = null
  }

  /** 设置预览结果 */
  function setPreview(p: PreviewResponse | null) {
    preview.value = p
  }

  /** 设置执行结果 */
  function setExecuteResult(r: ExecuteResponse | null) {
    executeResult.value = r
  }

  /** 设置来源类型 */
  function setSourceType(t: 'directory' | 'zip') {
    sourceType.value = t
  }

  /** 设置 zip 路径 */
  function setZipPath(p: string) {
    zipPath.value = p
  }

  /** 设置临时解压根目录 */
  function setExtractRoot(p: string) {
    extractRoot.value = p
  }

  /** 设置输出目录 */
  function setOutputDir(d: string) {
    outputDir.value = d
  }

  /** 设置官方拉取记录的源码版本信息（下载响应带回；本地项目保持 null） */
  function setSourceVersionInfo(v: SourceVersionInfo | null) {
    sourceVersionInfo.value = v
  }

  /** 设置改造执行中标记（run() 开始置位、finally 清除） */
  function setExecuting(v: boolean) {
    executing.value = v
  }

  return {
    rootPath,
    projectInfo,
    logs,
    maxStep,
    params,
    preview,
    executeResult,
    sourceType,
    zipPath,
    downloadedZip,
    extractRoot,
    outputDir,
    sourceVersionInfo,
    requiresReview,
    executing,
    log,
    clearLogs,
    setRootPath,
    setProjectInfo,
    resetFlow,
    setParams,
    setPreview,
    setExecuteResult,
    setSourceType,
    setZipPath,
    setExtractRoot,
    setOutputDir,
    setSourceVersionInfo,
    setExecuting
  }
})
