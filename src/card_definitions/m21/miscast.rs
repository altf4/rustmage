pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::spell(INSTANT_OR_SORCERY)),
        &[Instruction::counter_unless_pay::<3>(
            CounterSubject::Targets,
        )],
    ),
    ..CardRules::EMPTY
};
