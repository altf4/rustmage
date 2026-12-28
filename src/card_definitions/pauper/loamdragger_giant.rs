pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 6),
    extras: &CardExtras {
        has_rules_abilities: Some(false),
        cost_alternatives: &[
            ManaCost {
                colored: [0, 0, 0, 2, 1, 0],
                generic: 4,
            },
            ManaCost {
                colored: [0, 0, 0, 1, 2, 0],
                generic: 4,
            },
            ManaCost {
                colored: [0, 0, 0, 0, 3, 0],
                generic: 4,
            },
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
