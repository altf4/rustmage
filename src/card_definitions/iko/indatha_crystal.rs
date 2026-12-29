pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::tap_for_colors::<{ colors::WHITE | colors::BLACK | colors::GREEN }>(),
        ActivatedAbility::cycling(generic(2)),
    ],
    ..CardRules::EMPTY
};
