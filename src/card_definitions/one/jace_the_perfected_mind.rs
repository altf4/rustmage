const PLAYER_TARGET: TargetPlan = one(TargetRule::Player {
    opponent_only: false,
});
const LOYALTY: ActivatedAbility = ActivatedAbility {
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    exhaust: false,
    once_per_turn: false,
    sorcery: true,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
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
                loyalty: Some(1),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Creature,
                min: 0,
                max: 1,
            }),
            program: &[Instruction::TargetStatsUntilNextTurn {
                power: -3,
                toughness: 0,
            }],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-2),
                ..ActivationCost::ZERO
            },
            targets: PLAYER_TARGET,
            program: &[
                Instruction::Mill(PlayerSet::Targeted, MillAmount::Fixed(3)),
                Instruction::IfAmountAtLeast {
                    value: AmountValue::Stat(StatValue::LargestGraveyard),
                    minimum: 20,
                    skip: 2,
                },
                Instruction::Draw(PlayerSet::Controller, 3),
                Instruction::Skip(1),
                Instruction::Draw(PlayerSet::Controller, 1),
            ],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(0),
                ..ActivationCost::ZERO
            },
            targets: PLAYER_TARGET,
            program: &[
                Instruction::SourceCounterCost {
                    kind: CounterKind::Loyalty,
                },
                Instruction::Mill(
                    PlayerSet::Targeted,
                    MillAmount::Amount(AmountValue::Multiple {
                        value: &AmountValue::ChosenX,
                        factor: 3,
                    }),
                ),
            ],
            ..LOYALTY
        },
    ],
    extras: &CardExtras {
        phyrexian_spell_symbols: &[PhyrexianSymbol::Mono(ChoiceColor::Blue)],
        replacement_effects: &[ReplacementSpec::Compleated],
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
