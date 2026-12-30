pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[Instruction::counter_unless_pay::<1>(
            CounterSubject::Targets,
        )],
    ),
    activated: &[ActivatedAbility::cycling(ManaCost::BLUE)],
    ..CardRules::EMPTY
};
