const OIL: ScalingModifier =
    ScalingModifier::source(StatValue::SourceCounters(CounterKind::Oil), 1, 1);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Noncreature,
            ordinal: None,
        },
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::Oil,
            1,
        )],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(OIL)],
    }],
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Oil, 1)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
