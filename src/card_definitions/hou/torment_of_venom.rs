pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::put_counters(Subject::Targets, CounterKind::MinusOne, 3),
            Instruction::SacrificeDiscardOrLoseLife {
                player: PlayerSet::TargetController,
                repetitions: AmountValue::Fixed(1),
                life: 3,
                exclude_target: true,
            },
        ],
    ),
    ..CardRules::EMPTY
};
