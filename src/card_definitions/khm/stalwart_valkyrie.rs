pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::SelfAlternativeManaAndGraveyardExile {
                mana: ManaCost {
                    generic: 1,
                    colored: [1, 0, 0, 0, 0, 0],
                },
                kinds: CREATURE_KIND as u8,
            },
        ],
    }],
    ..CardRules::EMPTY
};
