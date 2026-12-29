pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Search your library for a basic land card, reveal it, put it into your hand, then shuffle.",
            targets: TargetPlan::NONE,
            program: &[Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::BasicLand,
                1,
            ))],
        },
        SpellMode {
            text: "Target creature gets +2/+2 until end of turn.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::grow(Subject::Targets, 2, 2)],
        },
    ]),
    ..CardRules::EMPTY
};
