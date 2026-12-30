pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::VIGILANCE,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP.with_self_sacrifice(),
        one(TargetRule::Filtered {
            base: &object(CREATURE_KIND | ARTIFACT_KIND | ENCHANTMENT_KIND),
            predicate: &TargetPredicate::Legendary,
        }),
        &[Instruction::DESTROY],
    )],
    ..CardRules::EMPTY
};
