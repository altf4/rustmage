const TREASURE: Card = Card::from_catalogue_id(5302);

const EXTRA: ReplacementSpec = ReplacementSpec::AddTokenForSubtype {
    subtype: "Treasure",
    token: TREASURE,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, EXTRA)],
    }],
    extras: &CardExtras {
        replacement_effects: &[EXTRA],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
