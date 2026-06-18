//! The rules for the `parent` relation of the composite states.
//!
//! Each composite state has at most one parent, so that the relation forms
//! chains. A chain that returns to a state of its own has no outermost state,
//! and no configuration of the machine can contain it.

use syn::Error;

use super::Composite;

/// Reports each cycle of the `parent` relation once, and leaves the
/// composite state at the reported value without a parent.
///
/// A cycle of one state, which names itself as its parent, is a cycle too. The
/// error stands at the value of the key `parent` of the first state of the cycle
/// in source order. The model that remains has no cycle, so that no later stage
/// walks a chain that does not end.
pub(super) fn report_cycles(composites: &mut [Composite], errors: &mut Vec<Error>) {
    // The index of the parent of each composite state, with the relation as the
    // user wrote it.
    let parents: Vec<Option<usize>> = composites
        .iter()
        .map(|composite| {
            let parent = composite.parent.as_ref()?;

            composites
                .iter()
                .position(|candidate| candidate.variant == *parent)
        })
        .collect();
    let mut walked = vec![false; composites.len()];

    for start in 0..composites.len() {
        let mut path: Vec<usize> = Vec::new();
        let mut current = Some(start);

        // A walk ends at a state without a parent, at a state that an earlier
        // walk has seen, or at a state that the walk itself has seen. Only the
        // last case is a cycle that no earlier walk has reported.
        while let Some(index) = current {
            if walked[index] {
                break;
            }

            if let Some(position) = path.iter().position(|&seen| seen == index) {
                report(composites, &path[position..], errors);

                break;
            }

            path.push(index);
            current = parents[index];
        }

        for index in path {
            walked[index] = true;
        }
    }
}

/// Reports the cycle of the composite states `cycle` at the value of the key
/// `parent` of its first state in source order, and removes that value.
fn report(composites: &mut [Composite], cycle: &[usize], errors: &mut Vec<Error>) {
    let Some(&first) = cycle.iter().min() else {
        return;
    };
    let Some(parent) = composites[first].parent.take() else {
        return;
    };

    errors.push(Error::new(
        parent.span(),
        "Composite states contain each other. \
         Name another composite state here, or remove the key `parent`.",
    ));
}
