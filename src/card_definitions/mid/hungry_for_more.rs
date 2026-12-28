pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokensThenCleanup {
            token: Card::from_catalogue_id(8117),
            amount: AmountValue::Fixed(1),
            attacking: false,
            cleanup: rustmage_core::engine::temporary_tokens::TokenCleanup::NextEndStepSacrifice,
        }],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost {
            generic: 1,
            colored: [0, 0, 1, 1, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
