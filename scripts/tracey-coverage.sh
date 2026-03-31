#!/usr/bin/env bash
#
# Check the requirement files of this repository.
#
# The script is written against tracey release v1.4.0 (commit
# d8136970ad2bee3dd03bb8124da2292f10a9cf05). Change that pin and this header
# together when the output of tracey changes.
#
# Usage:
#
#   bash scripts/tracey-coverage.sh --scope
#   bash scripts/tracey-coverage.sh --help
#
# Run the script from any directory. It changes to the workspace root.
#
# --scope checks the requirement files and the tracey configuration:
#
# - The command tracey is on the PATH, and "tracey query status" lists the
#   specs uml and sotu. Use this check because "tracey query validate" exits
#   with status 0 when the configuration has an error.
# - Each file in docs/requirements/uml/ is a known file.
# - Each file holds the number of requirement markers that the table in
#   uml_table gives for its area.
# - Each requirement paragraph has a heading (### <title>), a marker of the
#   form uml[sm.<area>.<slug>] with the area of its file and a slug of
#   lowercase words joined by hyphens (a number is not a slug), a text, and a
#   last line with its source: the UML section and the page. The source line
#   holds no other part. No requirement id occurs twice.
# - No line of a requirement file holds an id of the old form (an upper case
#   area, hyphens and a number). A text cites another requirement as
#   `sm.<area>.<slug>`. No line refers to the document from which the rules
#   were extracted.
# - Each file in required_uml_files exists.
# - docs/requirements/sotu.md holds exactly the requirements that sotu_table
#   lists. A requirement that the table does not list, a listed requirement
#   that is missing, and an id that occurs twice are problems. A marker has
#   the form sotu[<group>.<name>] with lowercase letters, digits and hyphens
#   in both parts. Each requirement has a heading and a text. It ends with a
#   source line of the same shape as in the uml files if and only if the table
#   gives the source for its id. The checks of the previous item for old-form
#   ids and for the document from which the rules were extracted apply to this
#   file as well.
#
# Exit status: 0 when all checks pass, 1 when a check fails, 2 when the
# command line is wrong.

set -u

# MARK: Tables

# Lists one file of docs/requirements/uml/ on each line, with its area and the
# number of requirements that it holds.
uml_table() {
    printf '%s\n' \
        '01-vocabulary-and-model.md core 11' \
        '02-transitions.md trans 28' \
        '03-events-and-run-to-completion.md evt 26' \
        '04-pseudostates.md pseudo 22' \
        '05-hierarchy-and-regions.md hier 8' \
        '06-entry-exit-and-activities.md entry 18' \
        '07-submachines-and-connection-points.md sub 14' \
        '10-metaclass-constraints.md meta 23'
}

# Lists the requirements of docs/requirements/sotu.md in file order. Each line
# holds an id without the prefix and the word "source" if the requirement ends
# with a source line, or the word "none" if it has no source line.
sotu_table() {
    printf '%s\n' \
        'vp.initial-required source' \
        'vp.traversal-duration source' \
        'vp.dispatch-order source' \
        'vp.run-to-completion source' \
        'vp.selection source' \
        'vp.deferred-storage source' \
        'vp.branch-selection source' \
        'am.internal-kind source' \
        'am.default-history source' \
        'am.entry-behavior source' \
        'am.final-state source' \
        'am.submachine-regions source' \
        'root.exit-point none' \
        'root.terminate source' \
        'lifecycle.init source' \
        'lifecycle.resume none' \
        'lifecycle.rejection none' \
        'lifecycle.reset none' \
        'lifecycle.poison source' \
        'error.type source' \
        'error.selection source' \
        'error.completion source' \
        'error.execution source' \
        'error.recovery none' \
        'error.submachine none' \
        'state.data none' \
        'history.kind source' \
        'submachine.field source' \
        'submachine.events none' \
        'submachine.context none' \
        'submachine.modes none' \
        'illformed.local source' \
        'illformed.outcome source' \
        'illformed.continuation source' \
        'platform.no-std none' \
        'platform.no-alloc none' \
        'platform.safe none'
}

# Lists the files of uml_table that must exist. These are all files of the
# table.
required_uml_files() {
    uml_table | while read -r name _; do
        printf '%s\n' "$name"
    done
}

# MARK: Checks

failures=0

report() {
    printf '%s\n' "$1"
    failures=$((failures + 1))
}

# Checks one requirement file. Arguments: the path, the prefix (uml or sotu),
# the area (empty for sotu), the number of requirement markers that the file
# must hold, and the table of the requirement ids. The table is one word for
# each requirement in the form <id>:<source|none>. A uml file has no table.
# Prints one line for each problem and exits 1 from awk when there is a
# problem.
check_requirement_file() {
    awk -v file="$1" -v prefix="$2" -v area="$3" -v expected="$4" -v table="$5" '
        function fail(line, message) {
            if (line > 0) {
                printf "%s:%d: %s\n", file, line, message
            } else {
                printf "%s: %s\n", file, message
            }
            problems++
        }

        # Checks the paragraph that ends here.
        function finish() {
            if (!in_requirement) {
                return
            }
            in_requirement = 0
            if (!known_marker) {
                return
            }
            if (needs_source) {
                if (last !~ source_pattern) {
                    fail(marker_line, "The requirement " marker_id " does not end with a source line that names the UML section and the page, and nothing else.")
                } else if (lines < 3) {
                    fail(marker_line, "The requirement " marker_id " has no text.")
                }
            } else {
                if (last ~ /^Source:/) {
                    fail(marker_line, "The requirement " marker_id " ends with a source line, but its entry in the table has none.")
                } else if (lines < 2) {
                    fail(marker_line, "The requirement " marker_id " has no text.")
                }
            }
        }

        BEGIN {
            # The source line holds no colon after its label, so that no
            # trailing label with an identifier can follow the page.
            source_pattern = "^Source: OMG UML 2\\.5\\.1, [^:]*[0-9]+\\.[0-9]+[^:]* pp?\\. [0-9][^:]*\\.$"
            if (prefix == "uml") {
                marker_pattern = "^uml\\[sm\\.[a-z]+\\.[a-z]+(-[a-z]+)*(\\+[0-9]+)?\\]$"
                form = "uml[sm.<area>.<slug>]"
                form_rule = "The slug is made of lowercase words joined by hyphens, and it holds no number."
            } else {
                marker_pattern = "^sotu\\[[a-z0-9]+(-[a-z0-9]+)*\\.[a-z0-9]+(-[a-z0-9]+)*(\\+[0-9]+)?\\]$"
                form = "sotu[<group>.<name>]"
                form_rule = "The group and the name are made of lowercase letters and digits joined by hyphens."
            }
            listed = split(table, entries, " ")
            for (index_ = 1; index_ <= listed; index_++) {
                split(entries[index_], pair, ":")
                table_source[pair[1]] = pair[2]
                table_order[index_] = pair[1]
            }
            if (prefix == "sotu") {
                expected = listed
            }
        }

        /[S][M]-[A-Z]+-[0-9][0-9][0-9]/ {
            fail(NR, "The line holds an id of the old form. Write the id as sm.<area>.<slug>.")
        }

        tolower($0) ~ /[r]ulebook/ {
            fail(NR, "The requirement files must not refer to the rule" "book.")
        }

        /^$/ || /^#/ {
            finish()
            if ($0 ~ /^#/) {
                has_heading = 0
            }
        }

        /^### [^ ]/ {
            has_heading = 1
            next
        }

        /^(uml|sotu)\[/ {
            finish()
            if ($0 !~ marker_pattern) {
                fail(NR, "The marker \"" $0 "\" is not of the form " form " alone on its line. " form_rule)
                next
            }
            count++
            marker_id = substr($0, length(prefix) + 2, length($0) - length(prefix) - 2)
            sub(/\+[0-9]+$/, "", marker_id)
            if (prefix == "uml") {
                split(marker_id, part, ".")
                if (part[2] != area) {
                    fail(NR, "The marker " marker_id " is in a file for the area " area ".")
                }
                known_marker = 1
                needs_source = 1
            } else if (marker_id in table_source) {
                known_marker = 1
                needs_source = (table_source[marker_id] == "source")
            } else {
                fail(NR, "The marker " marker_id " is not in the table of sotu_table.")
                known_marker = 0
            }
            if (!has_heading) {
                fail(NR, "The marker " marker_id " does not follow a heading of the form \"### <title>\".")
            }
            has_heading = 0
            if (marker_id in seen) {
                fail(NR, "The marker " marker_id " occurs twice.")
            }
            seen[marker_id] = 1
            in_requirement = 1
            marker_line = NR
            lines = 1
            last = $0
            next
        }

        in_requirement {
            lines++
            last = $0
        }

        END {
            finish()
            if (count != expected) {
                fail(0, "The file holds " count + 0 " requirements. It must hold " expected ".")
            }
            for (index_ = 1; index_ <= listed; index_++) {
                if (!(table_order[index_] in seen)) {
                    fail(0, "The requirement " table_order[index_] " of the table is missing.")
                }
            }
            exit (problems > 0)
        }
    ' "$1"
}


# Checks that tracey loads the configuration with both specs. After a
# configuration error, tracey prints a banner, and it can still list the specs
# from an earlier good state. Both cases exit with status 0, so the check looks
# for the banner and for the specs.
check_tracey_specs() {
    local status spec

    if ! command -v tracey > /dev/null 2>&1; then
        report "The command tracey is not on the PATH."
        return
    fi
    status=$(tracey query status 2> /dev/null)
    if printf '%s\n' "$status" | grep -q 'CONFIG ERROR'; then
        report "tracey reports a configuration error. Run \"tracey query validate\" to see it."
    fi
    for spec in uml sotu; do
        if ! printf '%s\n' "$status" | grep -q "^$spec/"; then
            report "tracey does not list the spec $spec. Run \"tracey query validate\" to see the error."
        fi
    done
}

# Checks every file of docs/requirements/uml/ against uml_table.
check_uml_files() {
    local directory=docs/requirements/uml
    local path name area count entry known

    for path in "$directory"/*.md; do
        if [ ! -e "$path" ]; then
            break
        fi
        name=${path##*/}
        known=0
        while read -r entry area count; do
            if [ "$entry" = "$name" ]; then
                known=1
                if ! check_requirement_file "$path" uml "$area" "$count" ""; then
                    failures=$((failures + 1))
                fi
            fi
        done <<EOF
$(uml_table)
EOF
        if [ "$known" -eq 0 ]; then
            report "$path: The file is not in the table of uml_table."
        fi
    done
}

# Checks that every file of required_uml_files exists.
check_required_uml_files() {
    local name

    while read -r name; do
        if [ ! -f "docs/requirements/uml/$name" ]; then
            report "docs/requirements/uml/$name: The file does not exist."
        fi
    done <<EOF
$(required_uml_files)
EOF
}

# Checks docs/requirements/sotu.md against sotu_table.
check_sotu_file() {
    local path=docs/requirements/sotu.md
    local table

    if [ ! -f "$path" ]; then
        report "$path: The file does not exist."
        return
    fi
    table=$(sotu_table | tr ' \n' ': ')
    if ! check_requirement_file "$path" sotu "" 0 "$table"; then
        failures=$((failures + 1))
    fi
}

check_scope() {
    check_tracey_specs
    check_required_uml_files
    check_uml_files
    check_sotu_file
}

# MARK: Command line

usage() {
    printf '%s\n' 'Usage: bash scripts/tracey-coverage.sh --scope'
}

main() {
    case "${1:-}" in
        --scope)
            cd "$(dirname "$0")/.." || exit 2
            check_scope
            if [ "$failures" -gt 0 ]; then
                printf '%s\n' "The scope check found problems in $failures place(s)."
                exit 1
            fi
            printf '%s\n' 'The scope check passed.'
            ;;
        -h | --help)
            usage
            ;;
        *)
            usage >&2
            exit 2
            ;;
    esac
}

main "$@"
