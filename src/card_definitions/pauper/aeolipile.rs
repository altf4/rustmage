pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            sacrifice: true,
            ..ActivationCost::mana(generic(1))
        },
        one(TargetRule::Any),
        &[Instruction::damage(2)],
    )],
    ..CardRules::EMPTY
};
