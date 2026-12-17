#!/usr/bin/env bash
# 从文本文件提取夸克网盘 Cookie，写入 GitHub Secret 并触发 Release 发布流程。
# 凭证不会作为命令行参数传入，也不会被打印；读取成功后会清空并删除该文件。
#
# 用法：
#   bash scripts/set-quark-cookie.sh [cookie文件路径] [--dry-run]
# 默认文件路径：~/quark-cookie.txt
# 文件内容可以是：整行 Cookie 值、带 "Cookie:" 前缀的请求头，或直接粘贴的整段请求头。
set -euo pipefail

VERSION="${VERSION:-0.1.0}"
REPO="${GH_REPO:-Haiyuan-Zhang/awu-redactor}"
SITE_PAGE="${SITE_PAGE_PATH:-$HOME/vmshare/awooa/awooaWebnSpaSvr/works/awu-redactor/index.html}"
SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"

COOKIE_FILE="$HOME/quark-cookie.txt"
DRY_RUN=0
for arg in "$@"; do
  case "$arg" in
    --dry-run) DRY_RUN=1 ;;
    -*) echo "未知参数：$arg" >&2; exit 2 ;;
    *) COOKIE_FILE="$arg" ;;
  esac
done

if [ ! -f "$COOKIE_FILE" ]; then
  echo "找不到文件：$COOKIE_FILE" >&2
  echo "请把 Cookie 文本保存到 $HOME/quark-cookie.txt，或把文件路径作为第一个参数传入。" >&2
  exit 2
fi

KUAKE_COOKIE="$(python3 - "$COOKIE_FILE" <<'PY'
import re
import sys
from pathlib import Path

raw = Path(sys.argv[1]).read_text(encoding="utf-8", errors="ignore")
raw = raw.replace("\r\n", "\n").replace("\r", "\n")

def clean(value: str) -> str:
    value = value.strip()
    value = re.sub(r"^cookie\s*:\s*", "", value, flags=re.IGNORECASE)
    value = value.strip().strip('"').strip("'")
    return value.strip()

candidates = []
for line in raw.split("\n"):
    line = line.strip()
    if not line:
        continue
    if "__pus=" in line and "__puus=" in line:
        candidates.append(clean(line))
if not candidates:
    joined = " ".join(line.strip() for line in raw.split("\n") if line.strip())
    joined = clean(joined)
    if "__pus=" in joined and "__puus=" in joined:
        candidates.append(joined)

for cand in candidates:
    if "__pus=" in cand and "__puus=" in cand:
        print(cand)
        sys.exit(0)
sys.exit(3)
PY
)" || { echo "未能从 $COOKIE_FILE 中提取到同时包含 __pus= 与 __puus= 的 Cookie（请确认复制的是 pan.quark.cn 请求的完整 Cookie）" >&2; exit 2; }

# 读取后立即清空并删除凭证文件
if [ "$DRY_RUN" -eq 0 ]; then
  : > "$COOKIE_FILE" 2>/dev/null || true
  rm -f "$COOKIE_FILE" 2>/dev/null || true
fi

if [ "$DRY_RUN" -eq 1 ]; then
  # 只输出长度与关键字段是否存在，绝不打印凭证内容
  len="${#KUAKE_COOKIE}"
  case "$KUAKE_COOKIE" in
    *__pus=*__puus=*|*__puus=*__pus=*) has=yes ;;
    *) has=no ;;
  esac
  echo "提取成功：长度 $len，包含 __pus/__puus=$has（dry-run，未写入 Secret）"
  exit 0
fi

if [ -z "${KUAKE_COOKIE:-}" ]; then
  echo "提取结果为空，已中止" >&2
  exit 2
fi

export KUAKE_COOKIE
export SITE_PAGE_PATH="$SITE_PAGE"
exec bash "$SCRIPT_DIR/quark-ci-publish.sh" "$VERSION"
