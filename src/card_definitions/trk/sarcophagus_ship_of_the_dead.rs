// Complete Oracle behavior, checked against pinned XMage or official release notes.
const BASE: BaseStatSetter = BaseStatSetter {
    power: Some(4),
    toughness: Some(4),
    own_turn: false,
    condition: Some(StatValue::AtLeast {
        value: &StatValue::SourceCounters(CounterKind::Charge),
        minimum: 10,
    }),
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::CreatureGroupBonus {
                filters: &[CreatureFilter::OTHER_YOURS],
                stats: Stats {
                    power: 1,
                    toughness: 0,
                },
            }],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Type,
            fragments: &[
                StaticAbilityFragment::SourceCounterCreature {
                    own_turn: false,
                    kind: CounterKind::Charge,
                    minimum: 10,
                    form: SourceCreatureForm::AddCreature,
                    subtypes: &[],
                    keywords: Keywords::FLYING,
                },
                StaticAbilityFragment::BaseStatSetter(BASE),
            ],
        },
    ],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            event: &TriggerCondition::BattlefieldDeparture(DepartureRule::CREATURE_DIES),
            guard: StepGuard::SourceNoncreature,
        },
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::Charge,
            1,
        )],
    )],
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
