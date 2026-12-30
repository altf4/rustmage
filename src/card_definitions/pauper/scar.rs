pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::MinusOne,
            1,
        )],
    ),
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::RED],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
