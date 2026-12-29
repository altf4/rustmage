pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LANDFALL,
        &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::VIGILANCE,
        }],
    )],
    ..CardRules::EMPTY
};
