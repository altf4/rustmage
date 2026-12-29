const PLAYER_TARGET: TargetPlan = one(TargetRule::PLAYER);
const LOYALTY: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[])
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
            cost: ActivationCost::loyalty(1),
            targets: TargetPlan::up_to(1, TargetRule::CREATURE),
            program: &[Instruction::TargetStatsUntilNextTurn {
                power: -3,
                toughness: 0,
            }],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-2),
            targets: PLAYER_TARGET,
            program: &[
                Instruction::mill(PlayerSet::Targeted, 3),
                Instruction::IfAmountAtLeast {
                    value: AmountValue::Stat(StatValue::LargestGraveyard),
                    minimum: 20,
                    skip: 2,
                },
                Instruction::draw(3),
                Instruction::Skip(1),
                Instruction::draw(1),
            ],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(0),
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
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
