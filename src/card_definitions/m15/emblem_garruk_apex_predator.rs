pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Emblem,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::EachCreatureAttacksYou,
        &[
            Instruction::grow(Subject::Entering, 5, 5),
            Instruction::GrantKeywords {
                subject: Subject::Entering,
                keywords: Keywords::TRAMPLE,
            },
        ],
    )],
    ..CardRules::EMPTY
};
