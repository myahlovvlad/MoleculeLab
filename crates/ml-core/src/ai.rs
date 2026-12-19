//! Read-only AI application boundary. A proposal is data, never permission.
use crate::{compute::{plan, ExecutionPlan}, domain::TaskSpec, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResearchProposal {
    pub question: String,
    pub task: TaskSpec,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProposalReview {
    pub question: String,
    pub plan: ExecutionPlan,
    pub executes: bool,
}

pub fn review(proposal: &ResearchProposal) -> Result<ProposalReview> {
    Ok(ProposalReview { question: proposal.question.clone(), plan: plan(&proposal.task)?, executes: false })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn proposal_does_not_execute() {
        let proposal = ResearchProposal { question: "What is the formula?".into(), task: TaskSpec::water_example() };
        let review = review(&proposal).unwrap();
        assert!(!review.executes);
        assert!(review.plan.requires_user_confirmation);
    }
}
