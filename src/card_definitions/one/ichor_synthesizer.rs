const FOUR_OIL: StatValue = StatValue::AtLeast {
    value: &StatValue::SourceCounters(CounterKind::Oil),
    minimum: 4,
};
const BONUS: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: FOUR_OIL,
    stats: Stats {
        power: 2,
        toughness: 0,
    },
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Noncreature,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::put_counters(
            Subject::Source,
            CounterKind::Oil,
            1,
        )],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[
            StaticAbilityFragment::StaticRuleGrant(
                KeywordGrant::source(Keywords::CANT_BE_BLOCKED).when(FOUR_OIL),
            ),
            StaticAbilityFragment::ScalingModifier(BONUS),
        ],
    }],
    ..CardRules::EMPTY
};
