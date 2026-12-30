pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            exile_self: true,
            ..ActivationCost::ZERO
        },
        &[Instruction::grant_group(
            BattlefieldGroup::YOUR_CREATURES,
            Keywords::INDESTRUCTIBLE,
        )],
    )],
    ..CardRules::EMPTY
};
