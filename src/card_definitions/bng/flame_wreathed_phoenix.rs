pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        tribute: Some(2),
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfEntersTributeUnpaid,
            &[
                Instruction::GrantKeywordsForIncarnation {
                    subject: Subject::Source,
                    keywords: Keywords::HASTE,
                },
                Instruction::GrantSourcePermanentTrigger(1),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Granted(&TriggerCondition::SelfDies),
            &[Instruction::ReturnSourceFromFirstPublicZoneToHand],
        ),
    ],
    ..CardRules::EMPTY
};
