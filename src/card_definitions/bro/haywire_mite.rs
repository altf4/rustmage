pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::dies(&[Instruction::gain_life(2)])],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::GREEN).with_self_sacrifice(),
        one(TargetRule::Filtered {
            base: &TargetRule::ARTIFACT_OR_ENCHANTMENT,
            predicate: &TargetPredicate::WithoutKinds(CREATURE_KIND),
        }),
        &[Instruction::EXILE],
    )],
    ..CardRules::EMPTY
};
