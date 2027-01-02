pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::tap_mana(
            ManaRecipients::ControlledKindAndSubtype {
                kinds: CREATURE_KIND,
                subtype: "Sliver",
            },
            ManaProduction::any_color(1),
        )],
    }],
    ..CardRules::EMPTY
};
