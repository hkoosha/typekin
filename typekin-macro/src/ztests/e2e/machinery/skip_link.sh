#!/bin/sh
# The linker of the cross-target assembly fixtures, which need only rustc's
# object. It creates the output it is asked for, empty: without that file, Cargo
# would take the build for stale and compile it again on every run.
output=
while [ $# -gt 1 ]; do
    if [ "$1" = -o ]; then
        output=$2
    fi
    shift
done
: > "${output:?no output file}"
