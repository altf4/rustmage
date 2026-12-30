pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_UPKEEP,
            &[Instruction::Tap(Subject::Source)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::CardDrawn {
                relation: CastRelation::You,
                ordinal: Some(2),
            },
            &[Instruction::Untap(Subject::Source)],
        ),
    ],
    keywords: Keywords::VIGILANCE,
    ..CardRules::EMPTY
};
