pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCastMatchingSourceCounters {
            relation: CastRelation::You,
            kind: CounterKind::Soul,
            offset: 1,
        },
        &[
            Instruction::put_counters(Subject::Source, CounterKind::Soul, 1),
            Instruction::create_tokens(Card::from_catalogue_id(5618), 1),
        ],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupScaling {
            filters: &[CreatureFilter::YOURS.with_subtype("Spirit")],
            value: StatValue::AtLeast {
                value: &StatValue::SourceCounters(CounterKind::Soul),
                minimum: 5,
            },
            stats: Stats {
                power: 3,
                toughness: 3,
            },
        }],
    }],
    ..CardRules::EMPTY
};
