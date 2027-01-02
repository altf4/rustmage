pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::NoncreatureNonlandCardName),
        ..CardExtras::EMPTY
    },
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::OpponentCannotCastChosenName],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::NamedSpellReduction(2)],
        },
    ],
    ..CardRules::EMPTY
};
