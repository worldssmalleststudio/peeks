#!/bin/sh
# Runs the three suites side by side. Needs Rust, Python 3.11 or later, and Node 22 or later with `npm ci` run in js/.
cd "$(dirname "$0")" || exit 1
(cd rust && cargo test --all-features) &
rust=$!
(cd python && python3 -W error -m unittest discover tests) &
python=$!
(cd js && npm test)
js=$?
wait $python
python=$?
wait $rust && [ $js -eq 0 ] && [ $python -eq 0 ]
