pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            sacrifice: true,
            ..ActivationCost::mana(generic(4))
        },
        one(TargetRule::CREATURE),
        &[Instruction::damage(5)],
    )],
    ..CardRules::EMPTY
};
