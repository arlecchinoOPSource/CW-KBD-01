set -e
node_modules/.bin/rolldown viewer.js --format iife --minify -o dist.js
python3 pack.py
