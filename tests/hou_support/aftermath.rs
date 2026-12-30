use rustmage_core::cards::{
    authored::{CardExtras, CardRules},
    *,
};

pub(super) const AFTERMATH_THREAT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::create_tokens(
            Card::from_catalogue_id(11424),
            1,
        )],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(11401)),
        aftermath: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
