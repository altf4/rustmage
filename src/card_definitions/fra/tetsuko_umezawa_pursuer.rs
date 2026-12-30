// Direct typed rules from pinned Oracle and XMage; gated pending validation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::DOUBLE_STRIKE,
    triggers: &[
        TriggeredAbility::PROWESS,
        TriggeredAbility::untargeted(
            TriggerCondition::OpponentCreatureBlocksSmall,
            &[Instruction::damage_players(
                PlayerSet::EventObjectController,
                1,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
