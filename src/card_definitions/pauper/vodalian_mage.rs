pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Blue]))
        },
        one(TargetRule::SPELL),
        &[Instruction::counter_unless_pay::<1>(
            CounterSubject::Targets,
        )],
    )],
    ..CardRules::EMPTY
};
