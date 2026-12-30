pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::LIFELINK,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::PlayFromGraveyardOnceEachOwnTurn {
            spells: CastFilter::Permanent,
            maximum_mana_value: Some(2),
            lands: false,
            granted_trigger: None,
        }],
    }],
    extras: &CardExtras {
        companion: Some(CompanionCondition::MaximumPermanentManaValue(2)),
        cost_alternatives: &[
            ManaCost::with_symbols(1, &[ChoiceColor::White, ChoiceColor::Black]),
            ManaCost::with_symbols(1, &[ChoiceColor::White; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
