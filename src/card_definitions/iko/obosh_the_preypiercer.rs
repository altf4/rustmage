const DOUBLE: ReplacementSpec = ReplacementSpec::DoubleControlledOddManaValueDamage;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, DOUBLE)],
    }],
    extras: &CardExtras {
        companion: Some(CompanionCondition::OddNonlandManaValues),
        replacement_effects: &[DOUBLE],
        cost_alternatives: &[
            ManaCost {
                colored: [0, 0, 1, 1, 0, 0],
                generic: 3,
            },
            ManaCost {
                colored: [0, 0, 2, 0, 0, 0],
                generic: 3,
            },
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
