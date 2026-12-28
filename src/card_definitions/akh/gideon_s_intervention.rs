const PREVENT: ReplacementSpec = ReplacementSpec::PreventChosenNameDamageToControllerOrPermanent;
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::OpponentCannotCastChosenName],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Replacement(0, PREVENT)],
        },
    ],
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::CardName),
        replacement_effects: &[PREVENT],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
