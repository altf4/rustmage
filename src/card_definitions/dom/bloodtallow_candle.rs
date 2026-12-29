pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            sacrifice: true,
            ..ActivationCost::mana(generic(6))
        },
        one(TargetRule::CREATURE),
        &[Instruction::grow(Subject::Targets, -5, -5)],
    )],
    ..CardRules::EMPTY
};
