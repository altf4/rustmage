pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_ARTIFACT_ENTERS,
        &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::FLYING,
        }],
    )],
    ..CardRules::EMPTY
};
