pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::FirstTargetedByController,
        &[Instruction::grow(Subject::Source, 0, 2)],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(generic(1)).with_self_sacrifice(),
        one(TargetRule::ARTIFACT_OR_ENCHANTMENT),
        &[Instruction::DESTROY],
    )],
    ..CardRules::EMPTY
};
