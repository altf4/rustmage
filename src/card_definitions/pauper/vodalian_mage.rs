pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(ManaCost::BLUE),
        one(TargetRule::SPELL),
        &[Instruction::counter_unless_pay::<1>(
            CounterSubject::Targets,
        )],
    )],
    ..CardRules::EMPTY
};
