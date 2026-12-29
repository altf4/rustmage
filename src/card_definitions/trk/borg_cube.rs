// Complete Oracle and official Star Trek release-note behavior; no pinned XMage class exists.
const ARTIFACT_CREATURES: CountFilter = CountFilter {
    zone: CountZone::Battlefield,
    relation: 0,
    kind: 1 | 16,
    exclude: 0,
    subtype: None,
    basic: false,
    other: false,
    cards_only: false,
};
const AFFINITY: SpellReduction = SpellReduction {
    source_only: true,
    filter: CastFilter::Any,
    amount: SpellReductionAmount::Stat {
        value: StatValue::CountAllKinds(ARTIFACT_CREATURES),
        factor: 1,
    },
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};
const STATIONED: StatValue = StatValue::AtLeast {
    value: &StatValue::SourceCounters(CounterKind::Charge),
    minimum: 12,
};
const BASE: BaseStatSetter = BaseStatSetter {
    power: Some(6),
    toughness: Some(6),
    own_turn: false,
    condition: Some(STATIONED),
};
const GROUPS: &[StaticAbilityGroup] = &[
    StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(AFFINITY)],
    },
    StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::SourceCounterCreature {
                own_turn: false,
                kind: CounterKind::Charge,
                minimum: 12,
                form: SourceCreatureForm::AddCreature,
                subtypes: &[],
                keywords: Keywords::NONE,
            },
            StaticAbilityFragment::BaseStatSetter(BASE),
        ],
    },
    StaticAbilityGroup {
        line: 3,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::matching(
                CreatureFilter {
                    required_kinds: 16,
                    ..CreatureFilter::YOURS
                },
                Keywords::FLYING,
            )
            .when(StatValue::AtLeast {
                value: &StatValue::SourceCounters(CounterKind::Charge),
                minimum: 12,
            }),
        )],
    },
];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: GROUPS,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersOrAttacks,
        targets: TargetPlan::up_to(1, TargetRule::CREATURE),
        program: &[Instruction::AssimilateLinkedExileOrExileTarget],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::TapPermanents(1),
                filter: SacrificeFilter::OTHER_CREATURE,
            }),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::PutCounters {
            subject: Subject::Source,
            kind: CounterKind::Charge,
            amount: AmountValue::TappedCostCreaturePower,
        }],
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        sorcery: true,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
