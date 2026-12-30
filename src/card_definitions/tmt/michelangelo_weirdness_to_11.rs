pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5278),
        1,
    )])],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(
            0,
            ReplacementSpec::Counters {
                filter: ReplacementFilter::Creature,
                kind: Some(CounterKind::PlusOne),
                factor: 1,
                add: 1,
                effects_only: false,
            },
        )],
    }],
    ..CardRules::EMPTY
};
