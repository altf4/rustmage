pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YOUR_CREATURE),
        &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::PlusOne,
            3,
        )],
    ),
    extras: &CardExtras {
        omen_parent: Some(Card(5039)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
