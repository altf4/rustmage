pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            one(TargetRule::ARTIFACT_OR_ENCHANTMENT),
            &[Instruction::DESTROY],
        )
    }],
    ..CardRules::EMPTY
};
