pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::TAP_ANY_COLOR],
    extras: &CardExtras {
        snow: true,
        ..CardExtras::EMPTY
    },
    deck_limit: None,
    ..CardRules::EMPTY
};
