// Complete Oracle station and cloaking behavior, checked against pinned XMage.
const STATIONED: StatValue = StatValue::AtLeast {
    value: &StatValue::SourceCounters(CounterKind::Charge),
    minimum: 8,
};
const BASE: BaseStatSetter = BaseStatSetter {
    power: Some(4),
    toughness: Some(4),
    own_turn: false,
    condition: Some(STATIONED),
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::HEXPROOF).when(StatValue::SourceNoncreature),
            )],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Type,
            fragments: &[
                StaticAbilityFragment::SourceCounterCreature {
                    own_turn: false,
                    kind: CounterKind::Charge,
                    minimum: 8,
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
            event: &TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Noncreature,
                ordinal: None,
            },
            guard: StepGuard::SourceNoncreature,
        },
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::Charge,
            2,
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
