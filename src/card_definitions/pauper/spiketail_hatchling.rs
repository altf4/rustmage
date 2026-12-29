pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::ZERO.with_self_sacrifice(),
        one(TargetRule::SPELL),
        &[Instruction::counter_unless_pay::<1>(
            CounterSubject::Targets,
        )],
    )],
    ..CardRules::EMPTY
};
