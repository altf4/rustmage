const ENCHANTMENT_CREATURE: TargetPlan = one(TargetRule::Filtered {
    base: &TargetRule::in_your_graveyard(CREATURE_KIND),
    predicate: &TargetPredicate::Kinds(ENCHANTMENT_KIND),
});
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: ENCHANTMENT_CREATURE,
        program: &[Instruction::RETURN_TO_HAND],
    }],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::WHITE).with_self_sacrifice(),
        ENCHANTMENT_CREATURE,
        &[Instruction::RETURN_TO_HAND],
    )],
    ..CardRules::EMPTY
};
