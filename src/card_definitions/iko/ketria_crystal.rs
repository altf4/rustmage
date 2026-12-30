pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::tap_for_colors::<{ colors::BLUE | colors::RED | colors::GREEN }>(),
        ActivatedAbility::cycling(generic(2)),
    ],
    ..CardRules::EMPTY
};
