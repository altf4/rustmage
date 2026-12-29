const BOOST: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: StatValue::AtLeast {
        value: &StatValue::SourceCounters(CounterKind::Oil),
        minimum: 3,
    },
    stats: Stats {
        power: 3,
        toughness: 0,
    },
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(BOOST)],
    }],
    activated: &[ActivatedAbility::TAP_ANY_COLOR],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBecomesTapped,
        targets: one(TargetRule::graveyard(0, TargetRelation::Any)),
        program: &[
            Instruction::Exile,
            Instruction::put_counters(Subject::Source, CounterKind::Oil, 1),
        ],
    }],
    ..CardRules::EMPTY
};
