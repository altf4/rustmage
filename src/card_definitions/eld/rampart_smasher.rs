pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(
                0,
                &[
                    ChoiceColor::Red,
                    ChoiceColor::Green,
                    ChoiceColor::Green,
                    ChoiceColor::Green,
                ],
            ),
            ManaCost::with_symbols(
                0,
                &[
                    ChoiceColor::Red,
                    ChoiceColor::Red,
                    ChoiceColor::Green,
                    ChoiceColor::Green,
                ],
            ),
            ManaCost::with_symbols(
                0,
                &[
                    ChoiceColor::Red,
                    ChoiceColor::Red,
                    ChoiceColor::Red,
                    ChoiceColor::Green,
                ],
            ),
            ManaCost::with_symbols(0, &[ChoiceColor::Red; 4]),
        ],
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::CannotBeBlockedBySubtype("Knight"),
            StaticAbilityFragment::CannotBeBlockedBySubtype("Wall"),
        ],
    }],
    ..CardRules::EMPTY
};
