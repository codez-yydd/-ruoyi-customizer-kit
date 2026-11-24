# Codex 子代理安装

本目录提供五个 Codex 自定义子代理和一份调度规则。使用近期版本的 Codex，并确认当前账号和客户端可以使用 GPT-6 Luna、GPT-6.1 Terra 和 GPT-6.2 Sol。主会话建议选择 GPT-6.2 Sol、推理强度 Medium。

## 安装到 macOS 或 Linux

拉取仓库的最新版本，在仓库根目录运行：

```sh
codex_dir="${CODEX_HOME:-$HOME/.codex}"
mkdir -p "$codex_dir/agents"
cp -i agents/codex/agents/*.toml "$codex_dir/agents/"
```

把本目录中 `AGENTS.md` 的内容加入 `$codex_dir/AGENTS.md`。目标文件不存在时可直接复制，已有全局规则时请合并，并更新已有的同类调度规则。

## 安装到 Windows

拉取仓库的最新版本，在仓库根目录打开 PowerShell：

```powershell
$codexDir = if ($env:CODEX_HOME) { $env:CODEX_HOME } else { Join-Path $HOME '.codex' }
$agentDir = Join-Path $codexDir 'agents'
New-Item -ItemType Directory -Force -Path $agentDir | Out-Null
Copy-Item -Path 'agents/codex/agents/*.toml' -Destination $agentDir -Confirm
```

把本目录中 `AGENTS.md` 的内容加入 `$codexDir` 下的 `AGENTS.md`。已有全局规则时请合并。

## 项目级安装与检查

如果只想让单个项目使用这些角色，把 TOML 放在该项目根目录的 `.codex/agents/`，把调度规则合并到项目根目录的 `AGENTS.md`。

安装后打开一个新的 Codex 会话，可用「请调用 `project-explorer`，只读定位登录入口和相关测试」确认角色加载。后续更新时重新复制 TOML，并核对调度规则的差异。
