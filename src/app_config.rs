//! 编译期配置：`launcher.json` 在编译时通过 include_str! 嵌入二进制，
//! 运行时不可更改。修改配置后重新编译即生效。
//!
//! 字段说明：
//! - `app_name`: 应用名称（窗口标题、界面标题）
//! - `python_version`: 需要自动部署的 embed 版 Python 版本号
//!   （如 "3.10.11"，用于拼接镜像/python.org 的 embed zip 下载地址）
//! - `python_path`: Python 解释器路径（必填）。相对路径按启动器 exe 所在目录解析，
//!   也可写绝对路径。文件不存在时把 embed 版下载解压到该路径的父目录。
//!   启动器**只认这个路径**，永不使用系统（PATH 上的）Python。
//! - `install_packages`: 要安装/更新的主程序 pip 包名数组（纯名称，不含版本约束）
//! - `uninstall_packages`: 安装前额外卸载的旧包名数组（历史包名迁移用，可为空数组；
//!   安装前还会无条件卸载 `install_packages` 中的包）
//! - `entry_point`: 主程序入口点（`python -m <entry_point>` 的模块路径）
//! - `launch_command`: 启动主程序命令模板（必填），支持占位符：
//!   `{python}` 解释器路径、`{entry_point}` 入口点、
//!   `{extra_args}` 透传给主程序的额外参数

use serde_json::Value;
use std::sync::OnceLock;

use crate::i18n::{fill, strings};

/// launcher.json 绝对路径由 build.rs 注入：集成方通过环境变量 LMM_LAUNCHER_JSON
/// 指向源码树之外的配置，未设置时为源码根的 launcher.json
const CONFIG_JSON: &str = include_str!(env!("LMM_LAUNCHER_CONFIG"));

#[derive(Debug)]
pub struct AppConfig {
    pub app_name: String,
    pub python_version: String,
    /// 解释器路径（相对 exe 目录或绝对路径）。必填，指向的文件可以不存在——
    /// 不存在时由 deploy 下载 embed 版到它的父目录。
    pub python_path: String,
    pub install_packages: Vec<String>,
    pub uninstall_packages: Vec<String>,
    pub entry_point: String,
    pub launch_command: String,
    /// CLI 版专用的启动命令模板（可含 `{extra_args}`）。
    ///
    /// GUI 版用 `launch_command`（纯 GUI 入口，不含占位符，参数无处可去）；
    /// CLI 版需要把用户参数拼接进命令行，因此单独给一条模板。缺省时回退到
    /// `launch_command`，此时参数会被丢弃。
    pub launch_command_cli: Option<String>,
}

static CONFIG: OnceLock<AppConfig> = OnceLock::new();

pub fn get() -> &'static AppConfig {
    CONFIG.get_or_init(|| {
        let v: Value = serde_json::from_str(CONFIG_JSON)
            .unwrap_or_else(|e| panic!("{}", fill(strings().config_parse_fail, &[&e.to_string()])));
        AppConfig {
            app_name: v["app_name"].as_str().unwrap_or("App").to_string(),
            python_version: v["python_version"].as_str().unwrap_or("3.10.11").to_string(),
            python_path: required(&v, "python_path"),
            install_packages: string_array(&v, "install_packages"),
            // uninstall_packages 是可选字段（历史包名迁移用，可为空数组），
            // 只有 install_packages 强制非空。
            uninstall_packages: string_array_opt(&v, "uninstall_packages"),
            launch_command_cli: optional_string(&v, "launch_command_cli"),
            entry_point: required(&v, "entry_point"),
            launch_command: required(&v, "launch_command"),
        }
    })
}

/// 可选字符串字段：缺失或为空时返回 None（launch_command_cli 用）
fn optional_string(v: &Value, key: &str) -> Option<String> {
    v[key]
        .as_str()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(String::from)
}

/// 必填字符串数组字段：缺失或为空数组时 panic（install_packages 必须非空）
fn string_array(v: &Value, key: &str) -> Vec<String> {
    let arr = string_array_opt(v, key);
    if arr.is_empty() {
        panic!("{}", fill(strings().config_missing_field, &[key]));
    }
    arr
}

/// 可选字符串数组字段：缺失或为空数组时返回空 Vec（uninstall_packages 用）
fn string_array_opt(v: &Value, key: &str) -> Vec<String> {
    v[key]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default()
}

/// 必填字符串字段：缺失、非字符串或为空时立即 panic
fn required(v: &Value, key: &str) -> String {
    let s = v[key].as_str().unwrap_or("");
    if s.is_empty() {
        panic!("{}", fill(strings().config_missing_field, &[key]));
    }
    s.to_string()
}
