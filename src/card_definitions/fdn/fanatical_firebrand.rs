pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::TAP
        },
        one(TargetRule::Any),
        &[Instruction::damage(1)],
    )],
    keywords: Keywords::HASTE,
    ..CardRules::EMPTY
};
