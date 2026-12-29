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
            cost: ActivationCost::loyalty(0),
            program: &[
                Instruction::draw(1),
                Instruction::lose_life(1),
                Instruction::Proliferate(AmountValue::Fixed(1)),
            ],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-2),
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::MakeTargetsTreasure],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-9),
            targets: one(TargetRule::PLAYER),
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
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
