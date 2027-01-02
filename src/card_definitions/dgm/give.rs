pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::PlusOne,
            3,
        )],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(20006)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
