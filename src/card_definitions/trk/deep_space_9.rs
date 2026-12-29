// Complete pinned DeepSpace9.java and Oracle: each trigger moves one exact
// top-four batch to exile, then puts only its still-exiled permanents in play.
const ARRIVAL: &[Instruction] = &[
    Instruction::ExileTopLibraryRemember {
        players: PlayerSet::Controller,
        amount: AmountValue::Fixed(4),
    },
    Instruction::PutRememberedExiledPermanentsOntoBattlefield,
];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: ARRIVAL,
        },
        TriggeredAbility {
            condition: TriggerCondition::YOUR_UPKEEP,
            targets: TargetPlan::NONE,
            program: ARRIVAL,
        },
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
