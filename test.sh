#!/bin/sh
# Runs the test suites, one after the other, in about a minute. `./test.sh full` also looks at very many more
# Peeks. That takes minutes, and GitHub does it for every change.
# Needs Rust, Python 3.11 or later, and Node 22 or later with `npm ci` run in js/. Without Blood, its tests are left out.
cd "$(dirname "$0")" || exit 1
if [ "$1" = full ]; then
  export PEEKS_FULL=1
  set -- -- --include-ignored
else
  set --
fi
failed=0
(cd rust && cargo test --all-features "$@") || failed=1
(cd python && python3 -W error -m unittest discover tests) || failed=1
(cd js && npm test) || failed=1
if command -v blood >/dev/null; then
  (cd blood && blood test --release) || failed=1
else
  echo 'Blood is not installed, so its tests did not run.'
fi
exit $failed
