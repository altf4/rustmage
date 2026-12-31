pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::other_enters_you(EntryPredicate::ColorlessCreature),
        &[
            Instruction::may(1),
            Instruction::SetResolvedBaseStats {
                subject: Subject::Source,
                power: Some(ResolvedStatValue::EnteringPower),
                toughness: Some(ResolvedStatValue::EnteringToughness),
            },
        ],
    )],
    ..CardRules::EMPTY
};
