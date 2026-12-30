pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LANDFALL,
        &[Instruction::gain_life(1)],
    )],
    keywords: Keywords::DEFENDER,
    ..CardRules::EMPTY
};
