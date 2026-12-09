const OIL_GROWTH: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: StatValue::SourceCounters(CounterKind::Oil),
    stats: Stats {
        power: 1,
        toughness: 1,
    },
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(0, OIL_GROWTH)],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PermanentToGraveyard {
            kinds: 1 | 16,
            relation: CastRelation::You,
            exclude_source_kinds: 1 | 16,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::PutCounters {
            subject: Subject::Source,
            kind: CounterKind::Oil,
            amount: 1,
        }],
    }],
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Oil, 2)],
        scaling_modifiers: &[OIL_GROWTH],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
