import assert from 'node:assert/strict'
import { test } from 'node:test'
import { createServer } from 'vite'
import { createPinia } from 'pinia'
import { nextTick } from 'vue'

test('清理旧历史与向导凭据，保留运行参数，重新确认后才允许预览', async t => {
  const server = await createServer({ configFile: false, server: { middlewareMode: true, hmr: false, watch: null },
    optimizeDeps: { noDiscovery: true } })
  t.after(() => server.close())
  const secret = 'FAKE_ONLY_TEST'
  const params = {
    frontend_title: 'Demo', new_module_prefix: 'demo', enable_patch: true,
    db_password: secret, redis_password: secret, admin_password: secret, jwt_secret: secret,
    sms_access_key: secret, oss_secret_key: secret, nacos_password: secret, pay_api_v3_key: secret
  }
  const storage = new Map([
    ['ruoyi-forge-profiles', JSON.stringify([{ id: '1', params }])],
    ['rf-project-state-v1', JSON.stringify({ version: 1, state: {
      params, projectInfo: { confidence: { recognized: true } }, rootPath: 'example',
      preview: { success: true }, executeResult: { message: secret }
    } })]
  ])
  const previous = Object.getOwnPropertyDescriptor(globalThis, 'localStorage')
  Object.defineProperty(globalThis, 'localStorage', { configurable: true,
    value: { getItem: k => storage.get(k), setItem: (k, v) => storage.set(k, v) } })
  t.after(() => {
    if (previous) Object.defineProperty(globalThis, 'localStorage', previous)
    else delete globalThis.localStorage
  })
  const pinia = createPinia()
  const profiles = (await server.ssrLoadModule('/src/stores/profiles.ts')).useProfilesStore(pinia)
  const project = (await server.ssrLoadModule('/src/stores/project.ts')).useProjectStore(pinia)
  assert.equal(project.maxStep, 2)
  assert.equal(project.params.enable_patch, false)
  assert.equal(profiles.profiles[0].params.frontend_title, 'Demo')
  assert.ok([...storage.values()].every(s => !s.includes(secret)))
  project.setParams(params)
  profiles.addHistory(params)
  await nextTick()
  assert.equal(project.maxStep, 3)
  assert.equal(project.params.db_password, secret)
  assert.ok([...storage.values()].every(s => !s.includes(secret)))
})
