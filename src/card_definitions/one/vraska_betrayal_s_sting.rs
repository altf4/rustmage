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
            0,
            TargetPlan::NONE,
            &[
                Instruction::draw(1),
                Instruction::lose_life(1),
                Instruction::Proliferate(AmountValue::Fixed(1)),
            ],
        ),
        ActivatedAbility::loyalty(
            -2,
            one(TargetRule::CREATURE),
            &[Instruction::MakeTargetsTreasure],
        ),
        ActivatedAbility::loyalty(
            -9,
            one(TargetRule::PLAYER),
            &[Instruction::PutPlayerCountersScaled {
                players: PlayerSet::Targeted,
                kind: PlayerCounterKind::Poison,
                amount: AmountValue::TargetPlayerCounterDeficit {
                    kind: PlayerCounterKind::Poison,
                    total: 9,
                },
            }],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 6,
        phyrexian_spell_symbols: &[PhyrexianSymbol::Mono(ChoiceColor::Black)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
