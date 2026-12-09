const OIL_GROWTH: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: StatValue::SourceCounters(CounterKind::Oil),
    stats: Stats {
        power: 1,
        toughness: 0,
    },
};
const OIL: &[Instruction] = &[Instruction::PutCounters {
    subject: Subject::Source,
    kind: CounterKind::Oil,
    amount: 1,
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 1),
    keywords: Keywords::TRAMPLE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(0, OIL_GROWTH)],
    }],
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: OIL,
        },
        TriggeredAbility {
            condition: TriggerCondition::PermanentToGraveyard {
                kinds: 1 | 16,
                relation: CastRelation::You,
                exclude_source_kinds: 1 | 16,
            },
            targets: TargetPlan::NONE,
            program: OIL,
        },
    ],
    extras: &CardExtras {
        scaling_modifiers: &[OIL_GROWTH],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
