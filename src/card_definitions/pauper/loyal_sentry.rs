pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBlocksCreature,
        &[Instruction::DestroyEntering, Instruction::DestroySource],
    )],
    ..CardRules::EMPTY
};
