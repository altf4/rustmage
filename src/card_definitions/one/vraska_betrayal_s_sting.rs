const LOYALTY: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost::ZERO,
    cycling: false,
    exhaust: false,
    guard: ActivationGuard::Always,
    once_per_turn: false,
    origin: ActivationOrigin::Battlefield,
    program: &[],
    sorcery: true,
    targets: TargetPlan::NONE,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(
            0,
            ReplacementSpec::Compleated,
        )],
    }],
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(0),
                ..ActivationCost::ZERO
            },
            program: &[
                Instruction::Draw(PlayerSet::Controller, 1),
                Instruction::LoseLife(PlayerSet::Controller, 1),
                Instruction::Proliferate(AmountValue::Fixed(1)),
            ],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-2),
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Creature),
            program: &[Instruction::MakeTargetsTreasure],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-9),
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Player {
                opponent_only: false,
            }),
            program: &[Instruction::PutPlayerCountersScaled {
                players: PlayerSet::Targeted,
                kind: PlayerCounterKind::Poison,
                amount: AmountValue::TargetPlayerCounterDeficit {
                    kind: PlayerCounterKind::Poison,
                    total: 9,
                },
            }],
            ..LOYALTY
        },
    ],
    extras: &CardExtras {
        starting_loyalty: 6,
        phyrexian_spell_symbols: &[PhyrexianSymbol::Mono(ChoiceColor::Black)],
        replacement_effects: &[ReplacementSpec::Compleated],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
