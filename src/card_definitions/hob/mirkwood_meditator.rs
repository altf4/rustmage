pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LANDFALL,
        &[
            Instruction::may(1),
            Instruction::SetBaseStats {
                subject: Subject::Source,
                power: Some(4),
                toughness: Some(2),
            },
        ],
    )],
    ..CardRules::EMPTY
};
