use rustmage_core::cards::{
    authored::{CardExtras, CardRules},
    *,
};

pub(super) const AFTERMATH_THREAT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokens {
            token: Card::from_catalogue_id(11424),
            amount: 1,
            tapped: false,
        }],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(11401)),
        aftermath: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
