#!/usr/bin/env bash
# Usage: annotated.sh TITLE COMMAND [ARGS…]
#
# Runs COMMAND. When it fails, the end of its output also becomes an error annotation titled TITLE, so
# the reason shows on the run's page and through the checks API, without opening the log. Where the
# output has a panic, a stack overflow, a sanitizer's report or a compiler error, those lines and the few
# after each (the message, the test's name or the file and line, proptest's shrunk input) become a second
# annotation, "TITLE, where it failed",
# because a long tail (a fuzzer's statistics, a test's list of failures) can push them out of the last 30
# lines.
set -uo pipefail
title=$1
shift
log=$(mktemp)
"$@" 2>&1 | tee "$log"
status=${PIPESTATUS[0]}
if [ "$status" -ne 0 ]; then
  # Colour codes are dropped. Workflow commands encode %, CR and LF in the message, and also : and , in a
  # property such as the title (docs.github.com, "Workflow commands"). Lines that are workflow commands
  # already became annotations of their own. GitHub keeps the first 4 KB of a message.
  plain() { grep -v '^::' "$log" | sed -e 's/\x1b\[[0-9;]*m//g'; }
  encode() { sed -e 's/%/%25/g' -e 's/\r/%0D/g' | awk 'BEGIN { ORS = "%0A" } { print }'; }
  property=$(printf '%s' "$title" | sed -e 's/%/%25/g' -e 's/:/%3A/g' -e 's/,/%2C/g')
  where=$(plain | grep -E -A 6 'panicked at|has overflowed its stack|ERROR: (AddressSanitizer|LeakSanitizer|libFuzzer)|^error(\[E[0-9]+\])?: ' | head -n 40 | cut -c 1-1000)
  if [ -n "$where" ]; then
    echo "::error title=${property}%2C where it failed::$(printf '%s\n' "$where" | encode)"
  fi
  message=$(plain | tail -n 30 | encode)
  echo "::error title=${property}::${message}"
fi
rm -f "$log"
exit "$status"
