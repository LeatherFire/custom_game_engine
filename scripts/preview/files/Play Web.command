#!/bin/zsh
cd "${0:A:h}" || exit 1
path+=(/opt/homebrew/bin /usr/local/bin)
if ! command -v node >/dev/null 2>&1; then
  echo 'Node.js gerekli. Mac klasöründeki oyunları kurulum yapmadan açabilirsiniz.'
  echo 'Node.js is required for the local server. The games in Mac work without it.'
  exit 1
fi
exec node start.mjs --open
