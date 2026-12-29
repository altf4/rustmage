pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),

    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::Spore,
            1,
        )],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledCreatureActivation(0)],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            remove: Some((Some(CounterKind::Spore), 2)),
            ..ActivationCost::ZERO
        },
        &[Instruction::create_tokens(Card::from_catalogue_id(6979), 1)],
    )],
    ..CardRules::EMPTY
};
