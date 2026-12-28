pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Player {
                opponent_only: false,
            },
            min: 0,
            max: usize::MAX,
        }),
        &[Instruction::GainLife(
            PlayerSet::Targeted,
            AmountValue::Fixed(6),
        )],
    ),
    ..CardRules::EMPTY
};
