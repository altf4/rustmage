pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    extras: &CardExtras {
        has_rules_abilities: Some(false),
        cost_alternatives: &[
            ManaCost {
                colored: [0, 0, 1, 0, 1, 0],
                generic: 3,
            },
            ManaCost {
                colored: [0, 0, 0, 0, 2, 0],
                generic: 3,
            },
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
