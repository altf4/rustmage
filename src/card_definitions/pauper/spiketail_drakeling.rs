pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        one(TargetRule::SPELL),
        &[Instruction::counter_unless_pay(CounterSubject::Targets, 2)],
    )],
    ..CardRules::EMPTY
};
