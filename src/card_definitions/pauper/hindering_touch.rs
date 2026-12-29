pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[Instruction::counter_unless_pay::<2>(
            CounterSubject::Targets,
        )],
    ),
    triggers: &[TriggeredAbility::STORM],
    ..CardRules::EMPTY
};
