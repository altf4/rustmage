pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 6),
    extras: &CardExtras {
        has_rules_abilities: Some(false),
        cost_alternatives: &[
            ManaCost::with_symbols(4, &[ChoiceColor::Red, ChoiceColor::Red, ChoiceColor::Green]),
            ManaCost::with_symbols(
                4,
                &[ChoiceColor::Red, ChoiceColor::Green, ChoiceColor::Green],
            ),
            ManaCost::with_symbols(4, &[ChoiceColor::Green; 3]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
