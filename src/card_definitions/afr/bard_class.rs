const LEGENDARY_DISCOUNT: SpellReduction = SpellReduction {
    filter: CastFilter::Legendary,
    source_only: false,
    turn: CostTurn::Any,
    guard: StepGuard::ClassLevelAtLeast(2),
    amount: SpellReductionAmount::MatchingColors([0, 0, 0, 1, 1]),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::When {
            guard: StepGuard::ClassLevelAtLeast(3),
            event: &TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Legendary,
                ordinal: None,
            },
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ExileTopLibraryRemember {
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(2),
            },
            Instruction::GrantExiledResultPlay { next_turn: false },
        ],
    }],
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::ClassLevelExactly(1),
            cost: ActivationCost {
                colored: [0, 0, 0, 1, 1, 0],
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::GainClassLevel(2)],
            sorcery: true,
            once_per_turn: false,
            cycling: false,
            exhaust: false,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::ClassLevelExactly(2),
            cost: ActivationCost {
                generic: 3,
                colored: [0, 0, 0, 1, 1, 0],
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::GainClassLevel(3)],
            sorcery: true,
            once_per_turn: false,
            cycling: false,
            exhaust: false,
        },
    ],
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::ControlledLegendaryCreatureEntryCounter(
                    CounterKind::PlusOne,
                ),
            ],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CostReduction(0, LEGENDARY_DISCOUNT)],
        },
    ],
    extras: &CardExtras {
        cost_reductions: &[LEGENDARY_DISCOUNT],
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
