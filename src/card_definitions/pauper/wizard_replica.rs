pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::BLUE).with_self_sacrifice(),
        one(TargetRule::SPELL),
        &[Instruction::counter_unless_pay::<2>(
            CounterSubject::Targets,
        )],
    )],
    ..CardRules::EMPTY
};
