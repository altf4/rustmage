// Oracle and official Star Trek release notes; pinned XMage class is absent.
const BASE: BaseStatSetter = BaseStatSetter {
    power: Some(3),
    toughness: Some(4),
    own_turn: false,
    condition: Some(StatValue::AtLeast {
        value: &StatValue::SourceCounters(CounterKind::Charge),
        minimum: 8,
    }),
};
const WHALE_PERMANENTS: CountFilter = CountFilter {
    subtype: Some("Whale"),
    ..CountFilter::controlled(0)
};
const WHALE_COUNT: AmountValue = AmountValue::Sum(&[
    AmountValue::Stat(StatValue::TappedCount(WHALE_PERMANENTS)),
    AmountValue::Stat(StatValue::UntappedCount(WHALE_PERMANENTS)),
]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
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
    }],
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::may(1),
            Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::Subtype("Whale"),
                1,
            )),
        ]),
        TriggeredAbility::untargeted(
            TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
            &[
                Instruction::draw(1),
                Instruction::IfAmountAtLeast {
                    value: WHALE_COUNT,
                    minimum: 1,
                    skip: 2,
                },
                Instruction::If {
                    guard: StepGuard::NoExtraTurnBegunThisGame,
                    skip: 1,
                },
                Instruction::ExtraTurn {
                    power_up_prohibited: false,
                },
            ],
        ),
    ],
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
