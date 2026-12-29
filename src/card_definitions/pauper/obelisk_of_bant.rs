pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::tap_for_colors::<19>()],
    ..CardRules::EMPTY
};
