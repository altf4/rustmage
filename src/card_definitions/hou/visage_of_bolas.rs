pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::SearchLibraryAndOrGraveyardToHand(SearchFilter::Name(
            "Nicol Bolas, the Deceiver",
        )),
    ])],
    activated: &[ActivatedAbility::tap_for_colors::<
        { colors::BLUE | colors::BLACK | colors::RED },
    >()],
    ..CardRules::EMPTY
};
