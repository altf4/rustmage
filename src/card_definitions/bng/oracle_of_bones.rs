pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    keywords: Keywords::HASTE,
    extras: &CardExtras {
        tribute: Some(2),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersTributeUnpaid,
        &[Instruction::CastFilteredHandFree(
            CastFilter::InstantSorcery,
        )],
    )],
    ..CardRules::EMPTY
};
