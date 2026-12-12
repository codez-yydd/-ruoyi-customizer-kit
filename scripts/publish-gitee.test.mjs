import { test } from 'node:test'
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { publish } from './publish-gitee.mjs'

test('Gitee 补发先验证标签，断点续传，重复执行不覆盖文件', async t => {
  const tag = 'v1.1.1'
  const commit = () => 'a'.repeat(40)
  const args = [tag, '--apply']
  const old = { ...process.env }
  t.after(() => {
    for (const key of ['GITEE_TOKEN', 'GITEE_ASSET_DIR', 'GH_TOKEN']) {
      if (key in old) process.env[key] = old[key]
      else delete process.env[key]
    }
  })
  delete process.env.GITEE_ASSET_DIR
  process.env.GITEE_TOKEN = 'fake-gitee'
  process.env.GH_TOKEN = 'fake-github'
  const assets = Array.from({ length: 12 }, (_, i) => {
    const name = 'asset-' + i
    return { name, state: 'uploaded', size: name.length, browser_download_url: 'https://example.invalid/' + name,
      digest: 'sha256:' + createHash('sha256').update(name).digest('hex') }
  })
  let record = null
  const files = []
  let corrupt = true
  t.mock.method(globalThis, 'fetch', async (url, options) => {
    if (url.startsWith('https://api.github.com/')) {
      assert.equal(options.headers.Authorization, 'Bearer fake-github')
      return Response.json({ tag_name: tag, published_at: '2026-12-12', assets })
    }
    assert.equal(options.headers?.Authorization, undefined)
    if (url.startsWith('https://example.invalid/')) {
      const name = url.split('/').pop()
      return new Response(corrupt && name === 'asset-3' ? 'wrong' : name)
    }
    assert.ok(url.startsWith('https://gitee.com/api/v5/repos/codezwx/ruoyi-customizer-kit/releases'))
    if (url.endsWith('/tags/' + tag)) return Response.json(record)
    if (url.endsWith('/releases')) {
      assert.equal(record, null)
      const payload = JSON.parse(options.body)
      assert.equal(payload.access_token, 'fake-gitee')
      assert.equal(payload.target_commitish, commit())
      record = { id: 1, tag_name: payload.tag_name }
      return Response.json(record)
    }
    if (options.method === 'POST') {
      assert.equal(options.body.get('access_token'), 'fake-gitee')
      const { name, size } = options.body.get('file')
      assert.ok(!files.some(item => item.name === name))
      files.push({ name, size })
    }
    return Response.json(files)
  })
  await assert.rejects(publish(args, url => url), /双仓标签/)
  await publish([tag], commit)
  assert.equal(record, null)
  await assert.rejects(publish(args, commit), /摘要不匹配/)
  assert.equal(files.length, 3)
  corrupt = false
  await publish(args, commit)
  await publish(args, commit)
  assert.equal(files.length, 12)
  files[0].size++
  await assert.rejects(publish(args, commit), /大小不匹配/)
})
