pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessRevealEitherSubtype("Plains", "Swamp"),
    activated: &[ActivatedAbility::tap_for_colors::<5>()],
    ..CardRules::EMPTY
};
