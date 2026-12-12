// 跨平台发布入口。双仓操作默认只读，--apply 才会写入远端。
import { execFileSync } from 'node:child_process'
import { existsSync, readFileSync, writeFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'

process.chdir(fileURLToPath(new URL('..', import.meta.url)))
const [action, ...args] = process.argv.slice(2)
const apply = args.includes('--apply')
const read = file => readFileSync(file, 'utf8')
const git = (...argv) => execFileSync('git', argv, { encoding: 'utf8' }).trim()
const remotes = [['origin', 'master'], ['github', 'main']]
const version = JSON.parse(read('package.json')).version
const tag = 'v' + version
const versionFiles = [
  ['package.json', /("version":\s*")([^"]+)/],
  ['package-lock.json', /("version":\s*")([^"]+)/],
  ['package-lock.json', /("packages":\s*\{\s*"":\s*\{[^}]*?"version":\s*")([^"]+)/],
  ['src-tauri/tauri.conf.json', /("version":\s*")([^"]+)/],
  ['src-tauri/Cargo.toml', /(\[package\][^\[]*?version\s*=\s*")([^"]+)/],
  ['src-tauri/Cargo.lock', /(\[\[package\]\]\s+name = "ruoyi-forge"\s+version = ")([^"]+)/]
]

function versions(target) {
  if (!/^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$/.test(target ?? version)) throw Error('版本格式应为 x.y.z')
  const changes = new Map()
  for (const [file, pattern] of versionFiles) {
    const text = changes.get(file) ?? read(file)
    const match = text.match(pattern)
    if (!match) throw Error('未找到版本字段 ' + file)
    if (!target && match[2] !== version) throw Error(file + ' 版本不一致，请运行 npm run version:sync')
    if (target) changes.set(file, text.replace(pattern, (_, prefix) => prefix + target))
  }
  for (const [file, text] of changes) if (read(file) !== text) writeFileSync(file, text)
  console.log('已核对 npm、Cargo、Tauri 和锁文件版本', target ?? version)
}

function resources() {
  for (const name of ['ruoyi', 'ruoyi-vue', 'ruoyi-cloud']) {
    for (const file of ['detect', 'module-rules', 'replace-rules']) {
      JSON.parse(read('src-tauri/templates/' + name + '/' + file + '.json'))
    }
  }
  for (const tool of ['codex', 'claude', 'kimi', 'zcode']) {
    const ext = tool === 'codex' ? '.toml' : '.md'
    for (const role of ['code-reviewer','project-explorer','lightweight-developer','fullstack-developer','senior-fullstack-developer']) {
      const file = 'agents/' + tool + '/agents/' + role + ext
      if (!existsSync(file)) throw Error('缺少 ' + file)
    }
  }
}

function inspect(remote, branch, head, tagging) {
  const ref = 'refs/heads/' + branch
  const releaseRef = 'refs/tags/' + tag
  const url = git('remote', 'get-url', '--push', remote)
  const all = git('remote','get-url','--push','--all',remote)
  if (url !== all || url !== git('remote','get-url',remote)) throw Error(remote + ' 需要唯一且一致的拉取和推送 URL')
  const refs = new Map(git('ls-remote', remote, ref, releaseRef, releaseRef + '^{}')
    .split(/\r?\n/).filter(Boolean).map(line => line.split('\t').reverse()))
  const tip = refs.get(ref)
  if (!tip) throw Error(remote + ' 缺少 ' + ref)
  if (tip !== head) {
    if (tagging) throw Error(remote + '/' + branch + ' 尚未同步到 HEAD')
    try { git('merge-base', '--is-ancestor', tip, head) }
    catch { throw Error(remote + ' 无法确认快进，请先 fetch 并处理差异') }
  }
  const existing = refs.get(releaseRef + '^{}') ?? refs.get(releaseRef)
  if (tagging && existing && existing !== head) throw Error(remote + ' 已存在同名标签且指向其他提交')
  console.log(remote + '/' + branch, tip.slice(0, 10), tip === head ? '已同步' : '可快进', existing ? tag + ' 已存在' : '')
  return { remote, ref, existing, tip }
}

function main() {
  if (action === 'version') {
    if (args.length > 1) throw Error('仅接受一个版本号')
    return versions(args[0] ?? version)
  }
  if (!['push','tag','check'].includes(action)) throw Error('未知操作')
  const allowed = action === 'check' ? ['--local', '--ci'] : ['--apply']
  if (args.some(arg => !allowed.includes(arg))) throw Error('未知参数 ' + args.join(' '))
  versions()
  resources()
  if (args.includes('--ci') && process.env.GITHUB_REF_TYPE === 'tag' && process.env.GITHUB_REF_NAME !== tag) {
    throw Error('标签与项目版本不一致，应为 ' + tag)
  }
  if (args.includes('--local') || args.includes('--ci')) return
  const head = git('rev-parse','HEAD')
  const dirty = Boolean(git('status','--porcelain'))
  if (git('branch','--show-current') !== 'master') throw Error('请在本地 master 上执行')
  if (dirty && (apply || action === 'check')) throw Error('存在未提交修改，请先确认并提交')
  if (dirty) console.warn('演练仅检查已提交的 HEAD，工作区修改不会推送')
  const tagging = action !== 'push'
  const plans = remotes.map(([remote, branch]) => inspect(remote, branch, head, tagging))
  const ref = 'refs/tags/' + tag
  const localTag = tagging && git('tag','--list',tag)
  if (localTag && git('rev-parse', ref + '^{}') !== head) throw Error('本地同名标签指向其他提交')
  if (tagging && plans.every(plan => plan.existing)) throw Error(tag + ' 已在两个远端发布过，请更新版本')
  if (!apply) return console.log('检查完成，未写入远端')
  // 先检查两端，再顺序推送。某一端失败时可重新执行，跳过已同步的远端。
  if (tagging && !localTag) git('tag','-a',tag,head,'-m','RuoYi Forge ' + tag)
  for (const plan of plans) {
    if (tagging ? plan.existing : plan.tip === head) continue
    const spec = tagging ? ref + ':' + ref : head + ':' + plan.ref
    git('push','--no-follow-tags',plan.remote,spec)
    const after = inspect(plan.remote, plan.ref.slice('refs/heads/'.length), head, tagging)
    if (after.tip !== head || (tagging && after.existing !== head)) throw Error(plan.remote + ' 远端复核失败')
  }
}

try { main() } catch (error) { console.error(error.message); process.exitCode = 1 }
