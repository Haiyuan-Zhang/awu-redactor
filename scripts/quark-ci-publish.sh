#!/usr/bin/env bash
# One-shot helper: store KUAKE_COOKIE as a GitHub Secret (normally piped from
# a private terminal field), trigger the release workflow, wait for it,
# extract the Quark share link, remember it as a repository variable, and
# optionally backfill the local website product page placeholder.
#
# Usage:
#   KUAKE_COOKIE=... [SITE_PAGE_PATH=/path/to/works/awu-redactor/index.html] \
#     scripts/quark-ci-publish.sh [version]
set -euo pipefail

VERSION="${1:-0.1.0}"
REPO="${GH_REPO:-Haiyuan-Zhang/awu-redactor}"
SITE_PAGE="${SITE_PAGE_PATH:-}"

if [ -z "${KUAKE_COOKIE:-}" ]; then
  echo "KUAKE_COOKIE 为空，未执行任何操作" >&2
  exit 2
fi
command -v gh >/dev/null 2>&1 || { echo "未找到 gh 命令" >&2; exit 1; }

printf '%s' "$KUAKE_COOKIE" | gh secret set KUAKE_COOKIE -R "$REPO" >/dev/null
echo "已写入 GitHub Secret KUAKE_COOKIE（凭证不会显示，也不会写入仓库）"

gh workflow run release.yml -R "$REPO" -f "version=$VERSION" >/dev/null
sleep 5
RUN_ID="$(gh run list -R "$REPO" --workflow release.yml --event workflow_dispatch --limit 1 --json databaseId --jq '.[0].databaseId')"
echo "已触发 Release 工作流：https://github.com/$REPO/actions/runs/$RUN_ID"

while true; do
  STATUS="$(gh run view "$RUN_ID" -R "$REPO" --json status --jq '.status')"
  [ "$STATUS" = "completed" ] && break
  sleep 15
done

CONCLUSION="$(gh run view "$RUN_ID" -R "$REPO" --json conclusion --jq '.conclusion')"
if [ "$CONCLUSION" != "success" ]; then
  echo "工作流未成功（$CONCLUSION）：https://github.com/$REPO/actions/runs/$RUN_ID" >&2
  exit 1
fi

LINK="$(gh run view "$RUN_ID" -R "$REPO" --log | grep -oE 'https://pan\.quark\.cn/s/[A-Za-z0-9]+' | head -n1 || true)"
if [ -z "$LINK" ]; then
  echo "未在日志中找到夸克分享链接，请检查：https://github.com/$REPO/actions/runs/$RUN_ID" >&2
  exit 1
fi

gh variable set QUARK_SHARE_URL -R "$REPO" --body "$LINK" >/dev/null 2>&1 || true
echo "夸克网盘目录链接：$LINK"

if [ -n "$SITE_PAGE" ] && [ -f "$SITE_PAGE" ]; then
  python3 - "$SITE_PAGE" "$LINK" <<'PY'
import sys
from pathlib import Path

page = Path(sys.argv[1])
link = sys.argv[2]
text = page.read_text(encoding="utf-8")
if "__QUARK_SHARE_URL__" in text:
    page.write_text(text.replace("__QUARK_SHARE_URL__", link), encoding="utf-8")
    print("已回填官网产品页下载链接（仅本地文件，未部署）")
else:
    print("官网页面中没有占位符，未改动")
PY
fi
