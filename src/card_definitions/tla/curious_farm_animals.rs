pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::dies(&[Instruction::gain_life(3)])],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(generic(2)).with_self_sacrifice(),
        TargetPlan::up_to(1, TargetRule::ARTIFACT_OR_ENCHANTMENT),
        &[Instruction::DESTROY],
    )],
    ..CardRules::EMPTY
};
