pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExileDamagedIfDiesThisTurn,
            Instruction::damage_group(&[BattlefieldFilter::CREATURE], AmountValue::Fixed(2)),
        ],
    ),
    extras: &CardExtras {
        foretell_cost: Some(ManaCost {
            generic: 0,
            colored: [0, 0, 0, 1, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
