pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    extras: &CardExtras {
        has_rules_abilities: Some(false),
        cost_alternatives: &[
            ManaCost::with_symbols(3, &[ChoiceColor::Black, ChoiceColor::Green]),
            ManaCost::with_symbols(3, &[ChoiceColor::Green; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
