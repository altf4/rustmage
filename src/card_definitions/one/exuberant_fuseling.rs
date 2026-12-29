const OIL_GROWTH: ScalingModifier =
    ScalingModifier::source(StatValue::SourceCounters(CounterKind::Oil), 1, 0);
const OIL: &[Instruction] = &[Instruction::put_counters(
    Subject::Source,
    CounterKind::Oil,
    1,
)];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 1),
    keywords: Keywords::TRAMPLE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(OIL_GROWTH)],
    }],
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: OIL,
        },
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
                kinds: CREATURE_KIND | ARTIFACT_KIND,
                relation: CastRelation::You,
                subject: DepartureSubject::Other,
                ..DepartureRule::DIES
            }),
            targets: TargetPlan::NONE,
            program: OIL,
        },
    ],
    ..CardRules::EMPTY
};
