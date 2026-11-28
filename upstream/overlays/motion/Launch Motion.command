#!/bin/zsh
set -e
cd "${0:A:h}"
page=$(/usr/bin/curl --silent --fail --max-time 2 http://127.0.0.1:5180 2>/dev/null || true)
if [[ "$page" == *'<title>Iris Motion</title>'* ]]; then
  /usr/bin/open http://127.0.0.1:5180
  exit 0
fi
if [[ ! -d node_modules ]]; then
  npm ci --ignore-scripts
fi
if [[ ! -f local-dist/index.html ]]; then
  npm run build
fi
(sleep 1; /usr/bin/open http://127.0.0.1:5180) &
npm run preview
