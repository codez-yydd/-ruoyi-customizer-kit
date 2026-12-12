import { test } from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { execFileSync } from 'node:child_process'

// 整个演练使用本地临时仓库，避免读写开发者的分支、远端和标签。
test('双仓快进、演练、版本同步、标签冲突和部分推送恢复', t => {
  const tmp = fs.mkdtempSync(join(tmpdir(), 'forge-release-'))
  t.after(() => fs.rmSync(tmp, { recursive: true, force: true }))
  const cwd = join(tmp, 'project')
  fs.mkdirSync(cwd)
  const env = { ...process.env, GIT_ALLOW_PROTOCOL: 'file', GIT_CONFIG_NOSYSTEM: '1',
    GIT_CONFIG_GLOBAL: process.platform === 'win32' ? 'NUL' : '/dev/null' }
  for (const k of ['GIT_DIR','GIT_WORK_TREE','GIT_INDEX_FILE']) delete env[k]
  const exec = (file, args) => execFileSync(file, args, { cwd, env, stdio: 'pipe', encoding: 'utf8' }).trim()
  const git = (...args) => exec('git', args)
  const run = (...args) => exec(process.execPath, ['scripts/release.mjs', ...args])
  for (const path of ['package.json', 'package-lock.json', 'src-tauri/Cargo.toml', 'src-tauri/Cargo.lock',
    'src-tauri/tauri.conf.json', 'scripts/release.mjs','agents']) {
    fs.cpSync(path, join(cwd,path), { recursive: true })
  }
  for (const name of ['ruoyi', 'ruoyi-vue', 'ruoyi-cloud']) {
    for (const file of ['detect', 'module-rules', 'replace-rules']) {
      const path = 'src-tauri/templates/' + name + '/' + file + '.json'
      fs.cpSync(path, join(cwd, path))
    }
  }
  git('init', '--initial-branch=master')
  git('config','user.name','Local test')
  git('config','user.email','test@example.invalid')
  git('add','.')
  git('commit','-m','baseline')
  const base = git('rev-parse','HEAD')
  const endpoints = [['origin','master'],['github','main']]
  for (const [remote, branch] of endpoints) {
    const path = join(tmp, remote + '.git')
    git('init','--bare',path)
    git('remote','add',remote,path)
    git('push',remote,'HEAD:refs/heads/' + branch)
  }
  assert.throws(() => run('version','1.2'))
  run('version','99.2.1')
  run('check','--local')
  assert.throws(() => run('push','--apply'))
  git('commit','-am','bump')
  const head = git('rev-parse','HEAD')
  run('push')
  assert.ok(git('ls-remote','origin','refs/heads/master').startsWith(base))
  assert.throws(() => run('tag','--apply'))
  git('push','origin','master')
  run('push','--apply')
  run('check')
  run('tag')
  assert.equal(git('tag','--list'),'')
  run('tag','--apply')
  for (const [remote, branch] of endpoints) {
    assert.ok(git('ls-remote', remote,'refs/heads/' + branch).startsWith(head))
    assert.ok(git('ls-remote', remote,'refs/tags/v99.2.1^{}').startsWith(head))
  }
  assert.throws(() => run('tag','--apply'))
})
