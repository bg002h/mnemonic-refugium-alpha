//! Public-plan analysis, separate from actual create/admission.
//!
//! TEMPORARY RED scaffold: it exposes the accepted signature so behavioral
//! tests can compile. It deliberately supplies no known computed fact. Replace
//! this scaffold only after the complete public RED checkpoint is recorded.

use crate::api::Network;
use crate::api::plan::*;

fn pending<T>() -> PlanFact<T> {
    PlanFact::Unavailable(vec![PlanIssue {
        code: PlanIssueCode::InternalInvariant,
        refuge: None,
        field: "context".into(),
        input_index: None,
        source: None,
        line: None,
        detail: "public-plan analyzer not implemented (temporary RED scaffold)".into(),
    }])
}

pub(crate) fn analyze(req: &PlanRequest, network: Network) -> PlanAnalysis {
    PlanAnalysis {
        basis: req.clone(),
        network,
        context: pending(),
        tip: pending(),
        layout: pending(),
        mappings: pending(),
        counts: PlanCounts {
            refuges: pending(),
            paths: pending(),
            people: pending(),
            groups: pending(),
        },
        refuges: req
            .refuges
            .iter()
            .map(|refuge| PlanRefugeAnalysis {
                id: refuge.id,
                normalized: pending(),
                timing: pending(),
                paths: pending(),
                seats: pending(),
                alone: pending(),
                needs: pending(),
                creator: pending(),
                revocable_gift: pending(),
            })
            .collect(),
        notes: Vec::new(),
    }
}
