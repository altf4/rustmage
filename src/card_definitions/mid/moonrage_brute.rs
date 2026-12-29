pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FIRST_STRIKE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Ward,
        &[Instruction::CounterRelatedUnlessPayLife(3)],
    )],
    extras: &CardExtras {
        bound_face: Some(DayNight::Night),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
