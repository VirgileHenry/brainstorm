#!/usr/bin/env bash
# Is every rule module actually consulted?
#
# A rule module has to be registered in two places: `mod foo;` in its parent,
# and `foo::rules()` in that parent's `rules()` list. Miss the second and the
# module compiles, the rules are never consulted, and nothing happens -- there
# is no warning, no dead-code lint, nothing. AGENT.md calls this "the classic
# failure" and asks the reviewer to check it by hand, which is a check a script
# can do in a second and a reviewer can miss.
#
# It is not hypothetical. `rules/keyword_action.rs` has been sitting in the tree
# with both its `mod` line and its `rules()` call commented out since before this
# harness existed.
#
# Reports two things:
#   - a module file with no `mod` line in its parent: not in the module tree at
#     all, so not even compiled. A grep hit in one of these is not proof a rule
#     is live. There are 28 such files, 4099 lines and 56 rules between them,
#     which is why this prints a count and not a list by default.
#   - a module declared with `mod` whose `rules()` is never called: compiled,
#     linked, type-checked, and silently doing nothing. This is the one that
#     actually bites, because the module looks entirely fine.
#
# Exit 1 only on the second class. The first is a standing fact about the tree,
# not something an iteration broke, and failing every gate on it would be the
# harness fighting the agent. Pass --list to see them.

set -uo pipefail
cd "$(git rev-parse --show-toplevel)"

ROOT=boseiju_parser/src/ability_tree/rules
problems=0
undeclared=0
undeclared_lines=0
list=0
[[ ${1:-} == --list ]] && list=1

# Walk every directory that holds rule modules, including the root, and compare
# what is on disk against what its parent file declares and calls.
check_parent() {
  local dir=$1 parent=$2
  [[ -f $parent ]] || return 0

  local child
  for child in "$dir"/*.rs; do
    [[ -e $child ]] || continue
    local name
    name=$(basename "$child" .rs)

    if ! grep -qE "^[[:space:]]*(pub )?mod ${name};" "$parent"; then
      undeclared=$((undeclared + 1))
      undeclared_lines=$((undeclared_lines + $(wc -l < "$child")))
      (( list )) && echo "  not in the module tree: $child (parent: $parent)"
      continue
    fi

    # Only modules that expose rules() need to be in the rules() list; the rest
    # are helpers the siblings call directly.
    grep -q 'pub fn rules()' "$child" || continue

    if ! grep -qE "${name}::rules\(\)" "$parent"; then
      echo "NOT CONSULTED: $child defines rules() and $parent never calls ${name}::rules()"
      problems=$((problems + 1))
    fi
  done

  # Recurse into the directory that belongs to each submodule file.
  for child in "$dir"/*.rs; do
    [[ -e $child ]] || continue
    local name sub
    name=$(basename "$child" .rs)
    sub="$dir/$name"
    [[ -d $sub ]] && check_parent "$sub" "$child"
  done
  return 0
}

check_parent "$ROOT" "boseiju_parser/src/ability_tree/rules.rs"

if (( undeclared )); then
  echo "$undeclared rule module(s) ($undeclared_lines lines) are not in the module tree at all:"
  echo "their parent's \`mod\` line is missing or commented out, so they are not compiled."
  (( list )) || echo "Run dev/harness/rule_registration.sh --list to see them."
  echo
fi

if (( problems )); then
  echo "$problems rule module(s) are compiled and never consulted. Add the missing"
  echo "entry to the parent's rules() list -- the module looks fine and does nothing."
  exit 1
fi

echo "every rule module that defines rules() is consulted by its parent"
