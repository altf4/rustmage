pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            sacrifice: true,
            ..ActivationCost::mana(generic(5))
        },
        one(TargetRule::Any),
        &[Instruction::damage(3)],
    )],
    ..CardRules::EMPTY
};
