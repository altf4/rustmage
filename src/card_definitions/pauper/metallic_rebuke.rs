pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[Instruction::counter_unless_pay::<3>(
            CounterSubject::Targets,
        )],
    ),
    extras: &CardExtras {
        has_improvise: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
