const BASE: BaseStatSetter = BaseStatSetter {
    power: Some(3),
    toughness: Some(5),
    own_turn: false,
    condition: Some(StatValue::AtLeast {
        value: &StatValue::SourceCounters(CounterKind::Charge),
        minimum: 12,
    }),
};
const GROUPS: &[StaticAbilityGroup] = &[
    StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupScaling {
            filters: &[CreatureFilter::OTHER_YOURS],
            value: StatValue::AtLeast {
                value: &StatValue::SourceCounters(CounterKind::Charge),
                minimum: 2,
            },
            stats: Stats {
                power: 1,
                toughness: 1,
            },
        }],
    },
    StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::SourceCounterCreature {
                own_turn: false,
                kind: CounterKind::Charge,
                minimum: 12,
                form: SourceCreatureForm::ArtifactCreature,
                subtypes: &[],
                keywords: Keywords::FLYING.union(Keywords::LIFELINK),
            },
            StaticAbilityFragment::BaseStatSetter(BASE),
        ],
    },
];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: GROUPS,
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::TapPermanents(1),
                    filter: SacrificeFilter::OTHER_CREATURE,
                }),
                ..ActivationCost::ZERO
            },
            &[Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::Charge,
                amount: AmountValue::TappedCostCreaturePower,
            }],
        )
    }],
    ..CardRules::EMPTY
};
