pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfKicked { skip: 2 },
            Instruction::create_tokens(Card(6979), 4),
            Instruction::Skip(1),
            Instruction::create_tokens(Card(6979), 2),
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            generic: 4,
            ..ManaCost::ZERO
        }),

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
