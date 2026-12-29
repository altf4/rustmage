pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP.with_self_sacrifice(),
        one(TargetRule::in_your_graveyard(ENCHANTMENT_KIND)),
        &[Instruction::RETURN_TO_HAND],
    )],
    ..CardRules::EMPTY
};
