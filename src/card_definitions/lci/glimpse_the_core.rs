pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Search your library for a basic Forest card, put that card onto the battlefield tapped, then shuffle.",
            &[Instruction::search(SearchSpec::to_battlefield(
                SearchFilter::AllOf(&[SearchFilter::BasicLand, SearchFilter::Subtype("Forest")]),
                1,
                true,
            ))],
        ),
        SpellMode {
            text: "Return target Cave card from your graveyard to the battlefield tapped.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::in_your_graveyard(0),
                predicate: &TargetPredicate::Subtype("Cave"),
            }),
            program: &[Instruction::return_targets(ReturnSpec::OWNER.tapped())],
        },
    ]),
    ..CardRules::EMPTY
};
