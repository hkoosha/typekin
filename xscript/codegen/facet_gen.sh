#!/usr/bin/env bash
# Regenerates typekin/src/gen_*.rs, the stable and nightly facet traits and
# primitive impls, from typekin-macro's tables, in place. The proof engines are
# not generated.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."

TYPEKIN_FACET_WRITE=1 cargo "+${TYPEKIN_NIGHTLY:-nightly}" test --locked \
    -p typekin-macro --lib ztests::unit::t_facet_gen::tests::slow::facet_
