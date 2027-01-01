//! ADR 0040's check that batching the assembly fixture crate changes no
//! probe: every case built batched and alone, in every mode it has, on
//! every target and opt-level. It builds over 1,300 crates, so it runs on
//! request, through `xscript/asm/asm_layout.py`, when a case is added or the
//! toolchain moves.

use crate::fx_cross_asm::*;
use crate::*;

#[cfg(test)]
mod layout {
    use super::*;

    /// Two kinds of difference are reported, not failed: where `outlines`
    /// holds, since `build` already compiles each case alone there, and a
    /// probe whose raw/wrapped partner differs by the same diff (a shared
    /// callee specialized differently), since the comparison of the pair
    /// then holds in both layouts.
    #[test]
    #[ignore = "builds every case alone on every target and opt-level; run \
                by xscript/asm/asm_layout.py"]
    fn batched_matches_alone() {
        let targets = [
            None,
            Some(AARCH64),
            Some(ARMV7),
            Some(I686),
        ];
        let levels = [
            OptLevel::O0,
            OptLevel::O1,
            OptLevel::O2,
            OptLevel::O3,
            OptLevel::Os,
            OptLevel::Oz,
        ];
        let comparisons = std::thread::scope(|scope| {
            let handles = targets
                .iter()
                .flat_map(|target| {
                    return levels.iter().map(move |level| {
                        return scope
                            .spawn(move || compare_layouts(*target, *level));
                    });
                })
                .collect::<Vec<_>>();
            return handles
                .into_iter()
                .flat_map(|it| it.join().unwrap())
                .collect::<Vec<_>>();
        });

        let mut unexpected = Vec::new();
        let mut known = 0;
        for it in &comparisons {
            println!(
                "{}: {} of {} probes compared, {} differ",
                it.label,
                it.compared,
                it.declared,
                it.differences.len()
            );
            for (probe, diff) in &it.differences {
                let partner = match probe.strip_prefix("raw_") {
                    Some(rest) => Some(format!("wrapped_{rest}")),
                    None => probe
                        .strip_prefix("wrapped_")
                        .map(|rest| format!("raw_{rest}")),
                };
                let alike = partner.is_some_and(|partner| {
                    return it.differences.iter().any(|(other, other_diff)| {
                        return *other == partner && other_diff == diff;
                    });
                });
                let reason = if it.outlines {
                    "outliner"
                }
                else if alike {
                    "shared callee, alike in its pair"
                }
                else {
                    unexpected.push(format!("{} `{probe}`:\n{diff}", it.label));
                    continue;
                };
                known += 1;
                println!("  {probe} (known: {reason})");
            }
        }
        let compared = comparisons.iter().map(|it| it.compared).sum::<usize>();
        let declared = comparisons.iter().map(|it| it.declared).sum::<usize>();
        println!(
            "{} probes, {} targets, {} levels: {compared} comparisons, {} \
             unexpected differences, {known} known",
            declared / (targets.len() * levels.len()),
            targets.len(),
            levels.len(),
            unexpected.len()
        );
        assert!(
            unexpected.is_empty(),
            "probes differ batched (-) and alone (+):\n{}",
            unexpected.join("\n")
        );
    }
}
