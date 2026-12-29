pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LifeGained {
            first_only: false,
            own_turn: false,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            1,
        )],
    }],
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::FLYING.union(Keywords::VIGILANCE)).when(
                    StatValue::AtLeast {
                        value: &StatValue::SourceCounters(CounterKind::PlusOne),
                        minimum: 4,
                    },
                ),
            )],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::INDESTRUCTIBLE).when(StatValue::AtLeast {
                    value: &StatValue::SourceCounters(CounterKind::PlusOne),
                    minimum: 10,
                }),
            )],
        },
    ],
    ..CardRules::EMPTY
};
