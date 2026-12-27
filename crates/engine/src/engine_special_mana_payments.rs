//! Currently offered special payments, in the same order as the actor's choices.
use super::{Action, Mana};
use serde::Serialize;

/// Payment actions outside the ordinary spell, ability and combat payment domains.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ManaPaymentAction {
    PayFaceUp,
    PayRoomUnlock,
    PayPlot,
    PayForetell,
    PaySuspend,
    PayResolutionMana,
    PayCompanion,
}

/// One concrete allocation. Different alternatives can have different requirements,
/// so never combine components from separate rows into a new allocation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ManaPaymentChoice {
    pub action: ManaPaymentAction,
    pub payment: Mana,
}

impl From<ManaPaymentChoice> for Action {
    fn from(choice: ManaPaymentChoice) -> Self {
        let payment = choice.payment;
        match choice.action {
            ManaPaymentAction::PayFaceUp => Self::PayFaceUp { payment },
            ManaPaymentAction::PayRoomUnlock => Self::PayRoomUnlock { payment },
            ManaPaymentAction::PayPlot => Self::PayPlot { payment },
            ManaPaymentAction::PayForetell => Self::PayForetell { payment },
            ManaPaymentAction::PaySuspend => Self::PaySuspend { payment },
            ManaPaymentAction::PayResolutionMana => Self::PayResolutionMana { payment },
            ManaPaymentAction::PayCompanion => Self::PayCompanion { payment },
        }
    }
}

pub(super) fn special_mana_payments(actions: &[Action]) -> Vec<ManaPaymentChoice> {
    actions
        .iter()
        .filter_map(|action| {
            let (action, payment) = match *action {
                Action::PayFaceUp { payment } => (ManaPaymentAction::PayFaceUp, payment),
                Action::PayRoomUnlock { payment } => (ManaPaymentAction::PayRoomUnlock, payment),
                Action::PayPlot { payment } => (ManaPaymentAction::PayPlot, payment),
                Action::PayForetell { payment } => (ManaPaymentAction::PayForetell, payment),
                Action::PaySuspend { payment } => (ManaPaymentAction::PaySuspend, payment),
                Action::PayResolutionMana { payment } => {
                    (ManaPaymentAction::PayResolutionMana, payment)
                }
                Action::PayCompanion { payment } => (ManaPaymentAction::PayCompanion, payment),
                _ => return None,
            };
            Some(ManaPaymentChoice { action, payment })
        })
        .collect()
}
