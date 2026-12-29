pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::PlusOne,
            2,
        )],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card::from_catalogue_id(10546)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
