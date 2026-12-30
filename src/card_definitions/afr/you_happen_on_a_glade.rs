pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Journey On",
            &[Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::BasicLand,
                2,
            ))],
        ),
        SpellMode {
            text: "Make Camp",
            targets: one(TargetRule::in_your_graveyard(PERMANENT_KINDS)),
            program: &[Instruction::RETURN_TO_HAND],
        },
    ]),

    ..CardRules::EMPTY
};
