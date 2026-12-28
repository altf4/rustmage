pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: false,
        })),
        &[Instruction::LoseLife(
            PlayerSet::Targeted,
            AmountValue::Fixed(2),
        )],
    ),
    extras: &CardExtras {
        escape_cost: Some((
            ManaCost {
                generic: 3,
                colored: [0, 0, 1, 0, 0, 0],
            },
            3,
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
