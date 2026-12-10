pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::VIGILANCE,
    static_groups: &[
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::OpponentNamedSpellTax(2)],
        },
        StaticAbilityGroup {
            line: 3,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::NamedNonmanaActivationGenericIncrease(2)],
        },
    ],
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::CardNameAfterOpponentHand),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
