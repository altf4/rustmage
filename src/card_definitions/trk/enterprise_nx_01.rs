const BASE: BaseStatSetter = BaseStatSetter {
    power: Some(4),
    toughness: Some(3),
    own_turn: false,
    condition: Some(StatValue::AtLeast {
        value: &StatValue::SourceCounters(CounterKind::Charge),
        minimum: 6,
    }),
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 2,
    first_layer: AbilityLayer::Type,
    fragments: &[
        StaticAbilityFragment::SourceCounterCreature {
            own_turn: false,
            kind: CounterKind::Charge,
            minimum: 6,
            form: SourceCreatureForm::ArtifactCreature,
            subtypes: &[],
            keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
        },
        StaticAbilityFragment::BaseStatSetter(BASE),
    ],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: GROUPS,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[
            Instruction::Tap(Subject::Targets),
            Instruction::put_counters(Subject::Targets, CounterKind::Stun, 1),
        ],
    }],
    activated: &[ActivatedAbility::STATION],
    ..CardRules::EMPTY
};
