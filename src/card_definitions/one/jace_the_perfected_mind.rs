const PLAYER_TARGET: TargetPlan = one(TargetRule::PLAYER);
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
        ActivatedAbility::loyalty(
            1,
            TargetPlan::up_to(1, TargetRule::CREATURE),
            &[Instruction::TargetStatsUntilNextTurn {
                power: -3,
                toughness: 0,
            }],
        ),
        ActivatedAbility::loyalty(
            -2,
            PLAYER_TARGET,
            &[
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
        ),
        ActivatedAbility::loyalty(
            0,
            PLAYER_TARGET,
            &[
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
        ),
    ],
    extras: &CardExtras {
        phyrexian_spell_symbols: &[PhyrexianSymbol::Mono(ChoiceColor::Blue)],
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
