pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::DuringOpponentsTurn(&TriggerCondition::PlayerAttacksWithAtLeast(2)),
        &[Instruction::ProhibitBlocksThisCombat(Subject::Source)],
    )],
    ..CardRules::EMPTY
};
