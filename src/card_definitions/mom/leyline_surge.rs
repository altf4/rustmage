// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    deck_limit: None,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[Instruction::PutHandFiltered {
            filter: SearchFilter::Kinds(PERMANENT_KINDS),
            skip: 0,
        }],
    )],
    ..CardRules::EMPTY
};
