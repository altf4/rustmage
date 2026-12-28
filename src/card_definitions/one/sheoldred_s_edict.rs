const fn sacrifice(kinds: u8, tokens: Option<bool>) -> Instruction {
    Instruction::sacrifice(
        PlayerSet::Opponent,
        SacrificeFilter {
            kinds,
            tokens,
            ..SacrificeFilter::ANY
        },
        1,
    )
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Each opponent sacrifices a nontoken creature of their choice.",
            targets: TargetPlan::NONE,
            program: &[sacrifice(1, Some(false))],
        },
        SpellMode {
            text: "Each opponent sacrifices a creature token of their choice.",
            targets: TargetPlan::NONE,
            program: &[sacrifice(1, Some(true))],
        },
        SpellMode {
            text: "Each opponent sacrifices a planeswalker of their choice.",
            targets: TargetPlan::NONE,
            program: &[sacrifice(64, None)],
        },
    ]),
    ..CardRules::EMPTY
};
