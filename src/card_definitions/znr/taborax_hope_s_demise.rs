pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::LIFELINK).when(StatValue::AtLeast {
                value: &StatValue::SourceCounters(CounterKind::PlusOne),
                minimum: 5,
            }),
        )],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            nontoken: true,
            ..DepartureRule::YOUR_OTHER_CREATURE_DIES
        }),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            Instruction::IfEventObjectSubtype {
                subtype: "Cleric",
                skip: 3,
            },
            Instruction::may(2),
            Instruction::draw(1),
            Instruction::lose_life(1),
        ],
    }],
    ..CardRules::EMPTY
};
