const ALTERNATIVE: ManaCost = ManaCost {
    colored: [0, 0, 0, 1, 1, 0],
    generic: 0,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfTreasureManaAlternative(
            ALTERNATIVE,
        )],
    }],
    ..CardRules::EMPTY
};
