pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 6),
    extras: &CardExtras {
        has_rules_abilities: Some(false),
        cost_alternatives: &[
            ManaCost::with_symbols(3, &[ChoiceColor::White, ChoiceColor::Green]),
            ManaCost::with_symbols(3, &[ChoiceColor::White; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
