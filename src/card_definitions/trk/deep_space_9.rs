// Complete pinned DeepSpace9.java and Oracle: each trigger moves one exact
// top-four batch to exile, then puts only its still-exiled permanents in play.
const ARRIVAL: &[Instruction] = &[
    Instruction::ExileTopLibrary {
        players: PlayerSet::Controller,
        amount: AmountValue::Fixed(4),
        result: LibraryExile::Remember,
    },
    Instruction::PutRememberedExiledPermanentsOntoBattlefield,
];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(ARRIVAL),
        TriggeredAbility::untargeted(TriggerCondition::YOUR_UPKEEP, ARRIVAL),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupScaling {
            filters: &[CreatureFilter::YOURS],
            value: StatValue::AtLeast {
                value: &StatValue::SourceCounters(CounterKind::Charge),
                minimum: 9,
            },
            stats: Stats {
                power: 3,
                toughness: 3,
            },
        }],
    }],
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
