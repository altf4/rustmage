pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::CreatureType),
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::TAP_ANY_COLOR_FOR_CHOSEN_CREATURE_SPELL,
    ],
    ..CardRules::EMPTY
};
