pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessRevealEitherSubtype("Swamp", "Forest"),
    activated: &[ActivatedAbility::tap_for_colors::<20>()],
    ..CardRules::EMPTY
};
