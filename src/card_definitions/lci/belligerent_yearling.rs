pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::other_enters_you(EntryPredicate::subtypes(&["Dinosaur"])),
        &[
            Instruction::may(1),
            Instruction::SetResolvedBaseStats {
                subject: Subject::Source,
                power: Some(ResolvedStatValue::EnteringPower),
                toughness: None,
            },
        ],
    )],
    keywords: Keywords::TRAMPLE,
    ..CardRules::EMPTY
};
