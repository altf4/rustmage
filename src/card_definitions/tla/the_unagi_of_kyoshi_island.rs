// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLASH,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Ward,
            &[Instruction::CounterRelatedUnlessWaterbend(4)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::CardDrawn {
                relation: CastRelation::Opponent,
                ordinal: Some(2),
            },
            &[Instruction::draw(2)],
        ),
    ],
    ..CardRules::EMPTY
};
