pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[Instruction::ExileEachUntilNonlandCastRemainingFree { maximum_casts: 2 }],
    )],
    ..CardRules::EMPTY
};
