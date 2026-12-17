#!/usr/bin/env bash
# 私密读取夸克网盘 Cookie，写入 GitHub Secret 并触发 Release 发布流程。
# 凭证通过终端隐藏输入读取（不回显），不作为命令行参数传入，也不写入仓库文件。
# 用法：bash scripts/set-quark-cookie.sh [version]
set -euo pipefail

VERSION="${1:-0.1.0}"
REPO="${GH_REPO:-Haiyuan-Zhang/awu-redactor}"
SITE_PAGE="${SITE_PAGE_PATH:-$HOME/vmshare/awooa/awooaWebnSpaSvr/works/awu-redactor/index.html}"
SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"

if [ -z "${KUAKE_COOKIE:-}" ]; then
  printf '请粘贴夸克网盘 Cookie（需同时包含 __pus= 与 __puus=，输入不会回显，粘贴后按回车）：'
  IFS= read -r -s KUAKE_COOKIE
  printf '\n'
fi

if [ -z "$KUAKE_COOKIE" ]; then
  echo "未读取到内容，已中止" >&2
  exit 2
fi
case "$KUAKE_COOKIE" in
  *__pus=*__puus=*|*__puus=*__pus=*) ;;
  *)
    echo "Cookie 中没有同时出现 __pus 与 __puus，请确认复制的是 pan.quark.cn 请求的完整 Cookie 请求头" >&2
    exit 2
    ;;
esac

export KUAKE_COOKIE
export SITE_PAGE_PATH="$SITE_PAGE"
exec bash "$SCRIPT_DIR/quark-ci-publish.sh" "$VERSION"
