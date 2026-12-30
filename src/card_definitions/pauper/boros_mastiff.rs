pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksWithAtLeastOtherCreatures(2),
        &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::LIFELINK,
        }],
    )],
    ..CardRules::EMPTY
};
