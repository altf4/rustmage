pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLASH.union(Keywords::FLYING),
    extras: &CardExtras {
        foretell_cost: Some(ManaCost::with_symbols(2, &[ChoiceColor::Blue])),
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ForetellAnyTurnWithReduction(1)],
    }],
    ..CardRules::EMPTY
};
