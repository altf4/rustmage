pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::LIFELINK,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::GraveyardCardsCannotBeTargeted],
    }],
    extras: &CardExtras {
        disturb_cost: Some(ManaCost::with_symbols(
            2,
            &[ChoiceColor::White, ChoiceColor::Blue],
        )),
        ..CardExtras::TRANSFORMING
    },
    ..CardRules::EMPTY
};
