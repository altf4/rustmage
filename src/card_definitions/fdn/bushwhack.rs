pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Search your library for a basic land card, reveal it, put it into your hand, then shuffle.",
            &[Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::BasicLand,
                1,
            ))],
        ),
        SpellMode {
            text: "Target creature you control fights target creature you don't control.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::YOUR_CREATURE),
                TargetSpec::one(TargetRule::OPPOSING_CREATURE),
            ]),
            program: &[Instruction::Fight {
                source: 0,
                recipient: 1,
            }],
        },
    ]),
    ..CardRules::EMPTY
};
