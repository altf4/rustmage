const OIL: ScalingModifier = ScalingModifier {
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
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Noncreature,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::PutCounters {
            subject: Subject::Source,
            kind: CounterKind::Oil,
            amount: 1,
        }],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(0, OIL)],
    }],
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Oil, 1)],
        scaling_modifiers: &[OIL],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
