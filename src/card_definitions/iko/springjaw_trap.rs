pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::FLASH,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            sacrifice: true,
            ..ActivationCost::mana(generic(4))
        },
        one(TargetRule::Any),
        &[Instruction::damage(3)],
    )],
    ..CardRules::EMPTY
};
