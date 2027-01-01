pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::TRAMPLE,
    extras: &CardExtras {
        tribute: Some(3),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersTributeUnpaid,
        &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::HASTE,
        }],
    )],
    ..CardRules::EMPTY
};
