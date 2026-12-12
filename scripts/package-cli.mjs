import { execFileSync } from 'node:child_process'
import { cpSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync, rmSync } from 'node:fs'
import { resolve, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { createHash } from 'node:crypto'

process.chdir(fileURLToPath(new URL('..', import.meta.url)))
const version = JSON.parse(readFileSync('package.json', 'utf8')).version
const os = { win32: 'windows', darwin: 'macos', linux: 'linux' }[process.platform]
if (!os) throw Error('不支持的平台')
const win = os === 'windows'
const binary = win ? 'forge-cli.exe' : 'forge-cli'
const name = 'forge-cli-' + version + '-' + os + '-' + process.arch
const output = resolve('src-tauri/target/cli-bundles')
mkdirSync(output, { recursive: true })
const stage = mkdtempSync(join(output, 'stage-'))
const archive = join(output, name + (win ? '.zip' : '.tar.gz'))
try {
  const root = join(stage, name)
  mkdirSync(root)
  for (const file of ['agents', 'LICENSE', 'README.md', 'README.en.md', 'src-tauri/templates', 'src-tauri/target/release/' + binary]) {
    cpSync(file, join(root, file.split('/').pop()), { recursive: true })
  }
  const cli = join(root, binary)
  const run = argv => execFileSync(cli, argv, { cwd: root, encoding: 'utf8', env: { ...process.env, FORGE_SET: '' } }).trim()
  if (run(['--version']) !== 'forge-cli ' + version) throw Error('CLI 版本不符，请先构建')
  if (run(['templates']).split('\n').filter(s => s.includes('\t是\t')).length !== 3) throw Error('模板加载失败')
  const config = join(root, 'forge.example.json')
  run(['init-config', '--source', resolve('dev/ruoyi-backend'), '--package', 'com.example.demo',
    '--prefix', 'demo', '--title', 'Demo', '--output', join(stage,'example-out'), '--out', config])
  const sample = JSON.parse(readFileSync(config, 'utf8'))
  sample._source = './RuoYi-Vue'
  sample.output_dir = './demo'
  sample.ai_tools = ['codex','claude']
  sample.ai_docs = true
  sample.ai_agents = true
  writeFileSync(config, JSON.stringify(sample, null, 2) + '\n')
  execFileSync('tar', [win ? '-acf' : '-czf', archive, '-C', stage, name])
  const sha = createHash('sha256').update(readFileSync(archive)).digest('hex')
  writeFileSync(archive + '.sha256', sha + '  ' + name + (win ? '.zip' : '.tar.gz') + '\n')
  console.log(archive)
} finally {
  rmSync(stage, { recursive: true, force: true })
}
