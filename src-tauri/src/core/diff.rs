// 可选完整补丁。仅在隔离目录内运行 Git，保持原始字节、空文件、二进制和换行符。
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const MAX_PATCH_TOTAL_BYTES: u64 = 20 * 1024 * 1024;
const EXCLUDED: &[&str] = &[".git", "node_modules", "target", ".idea", "dist"];

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DiffSummary {
    pub added: usize,
    pub changed: usize,
    pub deleted: usize,
    pub binary: usize,
}

pub fn run_transform_diff(
    source_type: &str,
    source: &Path,
    output: &Path,
    report_dir: &Path,
    log: &dyn Fn(&str),
) -> Result<(DiffSummary, PathBuf), String> {
    let workspace = tempfile::Builder::new()
        .prefix("ruoyi-forge-diff-")
        .tempdir()
        .map_err(|e| format!("创建 Diff 基准目录失败：{e}"))?;
    let temp = workspace.path();
    log(&format!("Diff 临时目录：{}", temp.display()));
    let baseline = if source_type == "zip" {
        let extracted = temp.join("source");
        crate::utils::archive::extract_zip(source, &extracted)
            .map_err(|e| format!("解压原始压缩包构造 Diff 基准失败：{e}"))?;
        crate::utils::archive::find_project_root(&extracted)
    } else {
        source.to_owned()
    };
    let (summary, patch) =
        generate_diff(&baseline, output, temp).map_err(|e| format!("生成或验证补丁失败：{e}"))?;
    let path = report_dir.join("changes.patch");
    fs::copy(patch, &path).map_err(|e| format!("写入补丁失败：{e}"))?;
    log("changes.patch 已通过 git apply --check，包含配置原文，请勿公开分享");
    Ok((summary, path))
}

fn files(root: &Path) -> std::io::Result<BTreeSet<PathBuf>> {
    let mut files = BTreeSet::new();
    for entry in walkdir::WalkDir::new(root).into_iter().filter_entry(|e| {
        e.depth() == 0
            || !(EXCLUDED.contains(&e.file_name().to_string_lossy().as_ref())
                || (e.depth() == 1 && e.file_name() == ".ry-forge-report"))
    }) {
        let entry = entry?;
        if entry.file_type().is_file() {
            files.insert(entry.path().strip_prefix(root).unwrap().to_owned());
        }
    }
    Ok(files)
}

fn git(dir: &Path, ceiling: &Path) -> Command {
    let mut cmd = Command::new("git");
    cmd.current_dir(dir)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .env("GIT_CEILING_DIRECTORIES", ceiling)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env(
            "GIT_CONFIG_GLOBAL",
            if cfg!(windows) { "NUL" } else { "/dev/null" },
        )
        .args(["-c", "core.autocrlf=false", "-c", "core.safecrlf=false"]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    cmd
}

// 先筛选变化文件再复制，不改动源项目、不依赖其 Git 索引及全局配置。
fn generate_diff(base: &Path, out: &Path, temp: &Path) -> std::io::Result<(DiffSummary, PathBuf)> {
    use std::io::{Error, Read};
    let mut summary = DiffSummary::default();
    let left = files(base)?;
    let right = files(out)?;
    let a = temp.join("a");
    let b = temp.join("b");
    fs::create_dir(&a)?;
    fs::create_dir(&b)?;
    for rel in left.union(&right) {
        let old = left.contains(rel).then(|| base.join(rel));
        let new = right.contains(rel).then(|| out.join(rel));
        match (&old, &new) {
            (Some(x), Some(y)) => {
                if identical(x, y)? {
                    continue;
                }
                summary.changed += 1;
            }
            (Some(_), _) => summary.deleted += 1,
            _ => summary.added += 1,
        }
        let mut binary = false;
        for (source, dir) in [(old, &a), (new, &b)] {
            if let Some(src) = source {
                let dest = dir.join(rel);
                fs::create_dir_all(dest.parent().unwrap())?;
                fs::copy(&src, &dest)?;
                let mut head = [0u8; 8000];
                let n = fs::File::open(src)?.read(&mut head)?;
                binary |= head[..n].contains(&0);
            }
        }
        summary.binary += usize::from(binary);
    }
    let patch = temp.join("changes.patch");
    let diff = git(temp, temp.parent().unwrap())
        .args([
            "diff",
            "--no-index",
            "--no-prefix",
            "--no-color",
            "--no-renames",
            "--no-ext-diff",
            "--no-textconv",
            "--binary",
            "--",
            "a",
            "b",
        ])
        .stdout(fs::File::create(&patch)?)
        .output()
        .map_err(|e| Error::other(format!("请确认 Git 已安装：{e}")))?;
    if !matches!(diff.status.code(), Some(0 | 1)) {
        return Err(Error::other(
            String::from_utf8_lossy(&diff.stderr).to_string(),
        ));
    }
    if fs::metadata(&patch)?.len() > MAX_PATCH_TOTAL_BYTES {
        return Err(Error::other("补丁超过 20 MB，已取消导出，未截断文件"));
    }
    let check = git(&a, temp)
        .args(["apply", "--check", "--allow-empty", "--whitespace=nowarn"])
        .arg(&patch)
        .output()?;
    if !check.status.success() {
        return Err(Error::other(
            String::from_utf8_lossy(&check.stderr).to_string(),
        ));
    }
    Ok((summary, patch))
}

fn identical(x: &Path, y: &Path) -> std::io::Result<bool> {
    use std::io::Read;
    let mut a = fs::File::open(x)?;
    let mut b = fs::File::open(y)?;
    let mut remaining = a.metadata()?.len();
    if remaining != b.metadata()?.len() {
        return Ok(false);
    }
    let (mut l, mut r) = ([0u8; 16384], [0u8; 16384]);
    while remaining != 0 {
        let n = remaining.min(l.len() as u64) as usize;
        a.read_exact(&mut l[..n])?;
        b.read_exact(&mut r[..n])?;
        if l[..n] != r[..n] {
            return Ok(false);
        }
        remaining -= n as u64;
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_file(root: &Path, rel: &str, bytes: &[u8]) {
        let p = root.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, bytes).unwrap();
    }

    fn write_text(root: &Path, rel: &str, text: &str) {
        write_file(root, rel, text.as_bytes());
    }

    /// 修改：patch 含 git 风格 a/ b/ 头、hunk 头与 +/- 行（git apply 兼容格式验证）
    #[test]
    fn modified_file_produces_git_style_hunk() {
        let base = tempfile::tempdir().unwrap();
        let out = tempfile::tempdir().unwrap();
        write_text(
            base.path(),
            "src/App.java",
            "package com.ruoyi;\npublic class App {}\n",
        );
        write_text(
            out.path(),
            "src/App.java",
            "package com.demo;\npublic class App {}\n",
        );
        // 未变更文件：两侧字节相同，不进 patch
        write_text(base.path(), "README.md", "same\n");
        write_text(out.path(), "README.md", "same\n");

        let temp = tempfile::tempdir().unwrap();
        let (d, path) = generate_diff(base.path(), out.path(), temp.path()).unwrap();
        let patch = fs::read_to_string(path).unwrap();
        assert_eq!(d.changed, 1, "仅 1 个修改文件：{d:?}");
        assert_eq!(d.added + d.deleted + d.binary, 0);
        assert!(
            patch.contains("--- a/src/App.java\n"),
            "patch 应含 a/ 头：\n{}",
            patch
        );
        assert!(
            patch.contains("+++ b/src/App.java\n"),
            "patch 应含 b/ 头：\n{}",
            patch
        );
        assert!(patch.contains("@@"), "patch 应含 hunk 头：\n{}", patch);
        assert!(
            patch.contains("-package com.ruoyi;"),
            "应含删除行：\n{}",
            patch
        );
        assert!(
            patch.contains("+package com.demo;"),
            "应含新增行：\n{}",
            patch
        );
        assert!(
            !patch.contains("README.md"),
            "未变更文件不应进 patch：\n{}",
            patch
        );
    }

    /// 新增：/dev/null → b/ 头，全 + 行
    #[test]
    fn added_file_uses_dev_null_header() {
        let base = tempfile::tempdir().unwrap();
        let out = tempfile::tempdir().unwrap();
        write_text(out.path(), "docs/new.md", "hello\n");

        let temp = tempfile::tempdir().unwrap();
        let (d, path) = generate_diff(base.path(), out.path(), temp.path()).unwrap();
        let patch = fs::read_to_string(path).unwrap();
        assert_eq!(d.added, 1);
        assert!(
            patch.contains("--- /dev/null\n") && patch.contains("+++ b/docs/new.md\n"),
            "新增文件应为 /dev/null → b/ 头：\n{}",
            patch
        );
        assert!(patch.contains("+hello"), "应含新增内容行：\n{}", patch);
    }

    /// 删除：a/ → /dev/null 头，全 - 行
    #[test]
    fn deleted_file_outputs_removal_hunk() {
        let base = tempfile::tempdir().unwrap();
        let out = tempfile::tempdir().unwrap();
        write_text(base.path(), "old/legacy.txt", "gone\n");

        let temp = tempfile::tempdir().unwrap();
        let (d, path) = generate_diff(base.path(), out.path(), temp.path()).unwrap();
        let patch = fs::read_to_string(path).unwrap();
        assert_eq!(d.deleted, 1);
        assert!(
            patch.contains("--- a/old/legacy.txt\n") && patch.contains("+++ /dev/null\n"),
            "删除文件应为 a/ → /dev/null 头：\n{}",
            patch
        );
        assert!(patch.contains("-gone"), "应含删除内容行：\n{}", patch);
    }

    #[test]
    fn round_trip_raw_bytes_and_empty_files() {
        let base = tempfile::tempdir().unwrap();
        let out = tempfile::tempdir().unwrap();
        let temp = tempfile::tempdir().unwrap();
        write_file(base.path(), "msg.txt", &[0xb9, 0xdc, 0xc0, 0xed]);
        write_text(out.path(), "msg.txt", "管理");
        write_file(out.path(), "logo.png", &[0, 255, 42]);
        write_file(out.path(), "empty.txt", &[]);
        write_file(out.path(), "big.dat", &vec![b'x'; 2 * 1024 * 1024 + 1]);
        write_text(out.path(), "中文 名.vue", "a\r\nb\rc\n");
        let (d, path) = generate_diff(base.path(), out.path(), temp.path()).unwrap();
        assert_eq!(d.binary, 1);
        assert_eq!(d.changed, 1);
        assert_eq!(d.added, 4);
        assert!(git(base.path(), base.path().parent().unwrap())
            .args(["apply", "--whitespace=nowarn"])
            .arg(&path)
            .status()
            .unwrap()
            .success());
        for rel in files(out.path()).unwrap() {
            assert!(identical(&base.path().join(&rel), &out.path().join(&rel)).unwrap());
        }
    }

    /// 输出侧顶层 .ry-forge-report 目录（工具自产报告）不参与 diff
    #[test]
    fn report_dir_excluded_from_diff() {
        let base = tempfile::tempdir().unwrap();
        let out = tempfile::tempdir().unwrap();
        write_text(
            out.path(),
            ".ry-forge-report/20260101-000000/report.md",
            "# 报告\n",
        );
        write_text(
            out.path(),
            ".ry-forge-report/20260101-000000/changes.patch",
            "x\n",
        );

        let temp = tempfile::tempdir().unwrap();
        let (d, path) = generate_diff(base.path(), out.path(), temp.path()).unwrap();
        let patch = fs::read_to_string(path).unwrap();
        assert_eq!(d.added, 0, "报告目录不应计入：{d:?}");
        assert!(patch.is_empty());
    }

    /// P1 回归：构建产物不污染 diff——输出侧冒烟产物（node_modules / target /
    /// dist）不计「新增」，基准侧同名目录（directory 来源的用户源目录含构建产物）
    /// 不计「删除」，普通文件的 diff 不受排除规则影响。
    #[test]
    fn build_artifacts_excluded_on_both_sides() {
        let base = tempfile::tempdir().unwrap();
        let out = tempfile::tempdir().unwrap();
        // 输出侧构建产物（前端冒烟 node_modules/dist、编译冒烟 target 原地生成）
        write_text(out.path(), "node_modules/x.js", "deps\n");
        write_text(out.path(), "target/classes/A.class", "binary-ish\n");
        write_text(out.path(), "dist/index.html", "<html>\n");
        // 基准侧构建产物（directory 来源基准为用户源目录，可能已被本地构建过）
        write_text(base.path(), "node_modules/y.js", "deps\n");
        write_text(base.path(), "ruoyi-admin/target/classes/B.class", "old\n");
        // 普通文件的正常 diff 不受影响
        write_text(base.path(), "pom.xml", "<artifactId>ruoyi</artifactId>\n");
        write_text(out.path(), "pom.xml", "<artifactId>demo</artifactId>\n");
        // 仅输出侧的普通新增
        write_text(out.path(), "docs/new.md", "hello\n");

        let temp = tempfile::tempdir().unwrap();
        let (d, path) = generate_diff(base.path(), out.path(), temp.path()).unwrap();
        let patch = fs::read_to_string(path).unwrap();
        assert_eq!(d.added, 1, "构建产物不计新增，仅 docs/new.md：{d:?}");
        assert_eq!(d.deleted, 0, "基准侧构建产物不计删除：{d:?}");
        assert_eq!(d.changed, 1, "普通文件正常 diff：{d:?}");
        assert!(
            !patch.contains("node_modules")
                && !patch.contains("target")
                && !patch.contains("dist/"),
            "构建产物不应进 patch：\n{}",
            patch
        );
        assert!(
            patch.contains("--- a/pom.xml\n") && patch.contains("+++ b/docs/new.md\n"),
            "普通文件 diff 应正常输出：\n{}",
            patch
        );
    }

    /// P1 回归：排除规则对任意深度生效（嵌套模块下的 node_modules 同样排除），
    /// 且 .git / .idea 等 staging 同口径目录不计入。
    #[test]
    fn exclusion_applies_at_any_depth() {
        let base = tempfile::tempdir().unwrap();
        let out = tempfile::tempdir().unwrap();
        write_text(out.path(), "ruoyi-ui/node_modules/pkg/index.js", "js\n");
        write_text(out.path(), ".git/config", "[core]\n");
        write_text(out.path(), ".idea/workspace.xml", "<xml>\n");
        // 基准侧深层产物同样排除（不产生幻影删除）
        write_text(base.path(), "ruoyi-ui/node_modules/other/index.js", "js\n");

        let temp = tempfile::tempdir().unwrap();
        let (d, path) = generate_diff(base.path(), out.path(), temp.path()).unwrap();
        let patch = fs::read_to_string(path).unwrap();
        assert_eq!(
            d.added + d.deleted + d.changed + d.binary,
            0,
            "任意深度的排除目录两侧均不应计入：{d:?}"
        );
        assert!(patch.is_empty());
    }

    /// 目录嵌套路径在 patch 头中统一为 / 分隔（Windows 反斜杠兼容 git apply）
    #[test]
    fn nested_paths_use_slash_separator_in_headers() {
        let base = tempfile::tempdir().unwrap();
        let out = tempfile::tempdir().unwrap();
        write_text(base.path(), "ruoyi-admin/src/main/java/App.java", "a\n");
        write_text(out.path(), "ruoyi-admin/src/main/java/App.java", "b\n");

        let temp = tempfile::tempdir().unwrap();
        let (_, path) = generate_diff(base.path(), out.path(), temp.path()).unwrap();
        let patch = fs::read_to_string(path).unwrap();
        assert!(
            patch.contains("--- a/ruoyi-admin/src/main/java/App.java\n"),
            "嵌套路径应为 / 分隔：\n{}",
            patch
        );
        assert!(!patch.contains('\\'), "patch 头不应含反斜杠：\n{}", patch);
    }

    /// run_transform_diff 的 directory 基准：changes.patch 写入报告目录并返回摘要
    #[test]
    fn run_transform_diff_directory_source_writes_patch() {
        let base = tempfile::tempdir().unwrap();
        let out = tempfile::tempdir().unwrap();
        let report_dir = tempfile::tempdir().unwrap();
        write_text(base.path(), "pom.xml", "<artifactId>ruoyi</artifactId>\n");
        write_text(out.path(), "pom.xml", "<artifactId>demo</artifactId>\n");
        write_text(out.path(), "DELIVERY.md", "交付说明\n");

        let (summary, patch_path) = run_transform_diff(
            "directory",
            base.path(),
            out.path(),
            report_dir.path(),
            &|_| {},
        )
        .expect("directory 来源 diff 应成功");
        assert_eq!(patch_path, report_dir.path().join("changes.patch"));
        assert!(patch_path.is_file(), "changes.patch 应存在");
        assert_eq!(summary.changed, 1);
        assert_eq!(summary.added, 1);
        let patch = std::fs::read_to_string(&patch_path).unwrap();
        assert!(patch.contains("--- a/pom.xml\n") && patch.contains("+++ b/pom.xml\n"));
        assert!(patch.contains("--- /dev/null\n") && patch.contains("+++ b/DELIVERY.md\n"));
    }

    /// run_transform_diff 的 zip 基准：重新解压定位项目根，完成后清理临时目录
    #[test]
    fn run_transform_diff_zip_source_extracts_and_cleans_up() {
        use std::io::Write;
        use zip::write::SimpleFileOptions;
        use zip::ZipWriter;

        let tmp = tempfile::tempdir().unwrap();
        // 原始 zip：单包装目录 RuoYi-Vue（find_project_root 应剥到该层）
        let zip_path = tmp.path().join("src.zip");
        {
            let file = std::fs::File::create(&zip_path).unwrap();
            let mut zw = ZipWriter::new(file);
            let opts = SimpleFileOptions::default();
            zw.start_file("RuoYi-Vue/pom.xml", opts).unwrap();
            zw.write_all(b"<artifactId>ruoyi</artifactId>\n").unwrap();
            zw.finish().unwrap();
        }
        // 输出目录：改造后的项目根（已剥掉包装目录）
        let out = tmp.path().join("out");
        std::fs::create_dir_all(&out).unwrap();
        std::fs::write(out.join("pom.xml"), "<artifactId>demo</artifactId>\n").unwrap();
        let report_dir = tempfile::tempdir().unwrap();

        let logged = std::cell::RefCell::new(Vec::new());
        let (summary, patch_path) =
            run_transform_diff("zip", &zip_path, &out, report_dir.path(), &|msg| {
                logged.borrow_mut().push(msg.to_string())
            })
            .expect("zip 来源 diff 应成功");
        assert_eq!(summary.changed, 1);
        let patch = std::fs::read_to_string(&patch_path).unwrap();
        assert!(
            patch.contains("--- a/pom.xml\n") && patch.contains("+++ b/pom.xml\n"),
            "应以剥掉包装目录的项目根为基准：\n{}",
            patch
        );
        assert!(
            !patch.contains("RuoYi-Vue/pom.xml"),
            "zip 包装目录不应出现在相对路径中：\n{}",
            patch
        );
        assert_cleaned(&logged.borrow());
    }

    fn assert_cleaned(messages: &[String]) {
        let temp = messages[0].strip_prefix("Diff 临时目录：").unwrap();
        assert!(!Path::new(temp).exists());
    }

    /// zip 基准解压失败：返回 Err 且不残留临时目录（失败容忍由管线兜底）
    #[test]
    fn run_transform_diff_bad_zip_returns_err_and_cleans_up() {
        let tmp = tempfile::tempdir().unwrap();
        let bad_zip = tmp.path().join("bad.zip");
        std::fs::write(&bad_zip, "not a zip").unwrap();
        let out = tmp.path().join("out");
        std::fs::create_dir_all(&out).unwrap();
        let report_dir = tempfile::tempdir().unwrap();

        let logged = std::cell::RefCell::new(Vec::new());
        let err = run_transform_diff("zip", &bad_zip, &out, report_dir.path(), &|msg| {
            logged.borrow_mut().push(msg.to_string())
        })
        .expect_err("非法 zip 应返回 Err");
        assert!(err.contains("Diff 基准"), "错误文案应说明失败环节：{err}");
        assert_cleaned(&logged.borrow());
    }
}
