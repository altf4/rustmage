pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentCannotCastChosenName],
    }],
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::NonlandNameFromRevealedOpponentHand),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
