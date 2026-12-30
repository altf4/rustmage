pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OncePerTurn(&TriggerCondition::ControlledCreatureTargetedByBackup),
        &[Instruction::CopyRelatedTriggeredAbility],
    )],
    ..CardRules::EMPTY
};
