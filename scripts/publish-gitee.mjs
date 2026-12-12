// Mirror an existing GitHub release. Never create a tag, replace an attachment or rebuild.
import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { readFile } from 'node:fs/promises'
import { join } from 'node:path'
import { pathToFileURL } from 'node:url'

const github = 'codez-yydd/-ruoyi-customizer-kit'
const gitee = 'codezwx/ruoyi-customizer-kit'
const api = 'https://gitee.com/api/v5/repos/' + gitee + '/releases'
function tagCommit(url, tag) {
  const ref = 'refs/tags/' + tag
  const refs = new Map(execFileSync('git', ['ls-remote', '--exit-code', url, ref, ref + '^{}'],
    { encoding: 'utf8', env: { ...process.env, GIT_TERMINAL_PROMPT: '0', GCM_INTERACTIVE: 'never' } })
    .trim().split(/\r?\n/).map(line => line.split('\t').reverse()))
  return refs.get(ref + '^{}') ?? refs.get(ref)
}

async function request(url, options = {}, missing = false) {
  const response = await fetch(url, {
    signal: AbortSignal.timeout(options.method ? 300000 : 60000),
    redirect: 'error', ...options
  })
  if (missing && response.status === 404) return null
  if (!response.ok) throw Error(new URL(url).pathname + ' HTTP ' + response.status)
  return response
}

async function release(tag) {
  const response = await request(api + '/tags/' + tag, {}, true)
  return response && await response.json()
}

async function files(id) {
  const list = await (await request(api + '/' + id + '/attach_files?per_page=100')).json()
  return new Map(list.map(file => [file.name, file]))
}

function checkFiles(assets, existing) {
  for (const asset of assets) {
    const file = existing.get(asset.name)
    if (file?.size != null && Number(file.size) !== asset.size)
      throw Error('已有同名附件大小不匹配，停止发布 ' + asset.name)
  }
  return assets.filter(asset => !existing.has(asset.name))
}

export async function publish([tag, mode, ...extra], resolveTag = tagCommit) {
  if (!/^v\d+\.\d+\.\d+$/.test(tag) || (mode && mode !== '--apply') || extra.length)
    throw Error('用法：node scripts/publish-gitee.mjs v1.1.1 [--apply]')
  const commit = resolveTag('https://github.com/' + github + '.git', tag)
  if (!commit || resolveTag('https://gitee.com/' + gitee + '.git', tag) !== commit)
    throw Error('双仓标签未指向同一提交')

  const headers = process.env.GH_TOKEN ? { Authorization: 'Bearer ' + process.env.GH_TOKEN } : {}
  const source = await (await request('https://api.github.com/repos/' + github + '/releases/tags/' + tag, { headers })).json()
  const assets = source.assets
  if (source.tag_name !== tag || !source.published_at || source.draft || source.prerelease ||
      assets.length !== 12 || new Set(assets.map(a => a.name)).size !== 12 ||
      !assets.every(a => a.state === 'uploaded' && a.size > 0 && /^[a-zA-Z0-9][a-zA-Z0-9._-]+$/.test(a.name)
        && /^sha256:[0-9a-f]{64}$/.test(a.digest)))
    throw Error('GitHub 正式发行版或 12 个附件不完整')

  let target = await release(tag)
  const missing = checkFiles(assets, target ? await files(target.id) : new Map())
  console.log(tag, commit, target ? '复用 Gitee 发行版' : '待创建 Gitee 发行版', '待同步附件', missing.length)
  if (!mode) return console.log('只读演练完成，添加 --apply 执行补发')
  const token = process.env.GITEE_TOKEN
  if (!token) throw Error('需要配置 GITEE_TOKEN')
  if (!target) {
    const response = await request(api, {
      method: 'POST', headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        access_token: token, tag_name: tag, target_commitish: commit,
        name: source.name, body: (source.body || '') + '\n\n[GitHub 原始发行版及备用下载](' + source.html_url + ')'
      })
    })
    target = await response.json()
  }
  if (!target?.id || target.tag_name !== tag) throw Error('未确认 Gitee 发行记录')
  for (const asset of missing) {
    console.log('校验附件', asset.name)
    const bytes = process.env.GITEE_ASSET_DIR
      ? await readFile(join(process.env.GITEE_ASSET_DIR, asset.name))
      : Buffer.from(await (await request(asset.browser_download_url, {
          redirect: 'follow', signal: AbortSignal.timeout(900000)
        })).arrayBuffer())
    if (bytes.length !== asset.size || 'sha256:' + createHash('sha256').update(bytes).digest('hex') !== asset.digest)
      throw Error('GitHub 附件摘要不匹配 ' + asset.name)
    const form = new FormData()
    form.append('access_token', token)
    form.append('file', new Blob([bytes]), asset.name)
    await request(api + '/' + target.id + '/attach_files', { method: 'POST', body: form })
    console.log('已上传', asset.name)
  }
  if ((await release(tag))?.id !== target.id || checkFiles(assets, await files(target.id)).length)
    throw Error('Gitee 发行版或附件不完整，可重新运行以补齐')
  console.log('已核对 12 个附件', 'https://gitee.com/' + gitee + '/releases/tag/' + tag)
}

if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) {
  publish(process.argv.slice(2)).catch(error => { console.error(error.message); process.exitCode = 1 })
}
