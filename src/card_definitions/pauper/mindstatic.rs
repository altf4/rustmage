pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[Instruction::counter_unless_pay::<6>(
            CounterSubject::Targets,
        )],
    ),
    ..CardRules::EMPTY
};
