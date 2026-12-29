pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::PlayersNoMaximumHandSize],
    }],
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::ZERO)
            },
            &[
                Instruction::ActivationXWithMinimum {
                    symbols: 2,
                    minimum: 0,
                },
                Instruction::Draw(PlayerSet::Each, AmountValue::ChosenX),
            ],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Blue]))
            },
            &[Instruction::Mill(
                PlayerSet::Opponent,
                MillAmount::Amount(AmountValue::Stat(StatValue::OpponentHandSize)),
            )],
        ),
    ],
    ..CardRules::EMPTY
};
