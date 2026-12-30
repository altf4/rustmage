pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledCreatureAttacksWithEqualPowerToughness,
        &[Instruction::GrantKeywords {
            subject: Subject::Entering,
            keywords: Keywords::TRAMPLE,
        }],
    )],
    keywords: Keywords::REACH,
    ..CardRules::EMPTY
};
