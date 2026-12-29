pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[
        ActivatedAbility::TAP_TWO_COLORLESS_FOR_ARTIFACTS,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::BLUE),
            &[Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::AnyOf(&[
                    SearchFilter::Name("Heart-Piercer Bow"),
                    SearchFilter::Name("Vial of Dragonfire"),
                ]),
                1,
            ))],
        ),
    ],
    ..CardRules::EMPTY
};
