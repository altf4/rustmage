pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OpponentTargetsControlledCreatureOfSubtype("Sliver"),
        &[Instruction::counter_unless_pay::<2>(
            CounterSubject::RelatedAbilityController,
        )],
    )],
    ..CardRules::EMPTY
};
