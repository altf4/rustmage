const OIL_GROWTH: ScalingModifier =
    ScalingModifier::source(StatValue::SourceCounters(CounterKind::Oil), 1, 1);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(OIL_GROWTH)],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            kinds: CREATURE_KIND | ARTIFACT_KIND,
            relation: CastRelation::You,
            subject: DepartureSubject::Other,
            ..DepartureRule::DIES
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::put_counters(
            Subject::Source,
            CounterKind::Oil,
            1,
        )],
    }],
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Oil, 2)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
