// Directly authored from the full pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility {
            guard: ActivationGuard::SourceEnteredOrControlsBasicLand,
            ..ActivatedAbility::tap_for_colors::<{ colors::BLUE | colors::BLACK }>()
        },
    ],
    ..CardRules::EMPTY
};
