const fn sacrifice(kinds: u16, tokens: Option<bool>) -> Instruction {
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
        SpellMode::untargeted(
            "Each opponent sacrifices a nontoken creature of their choice.",
            &[sacrifice(CREATURE_KIND, Some(false))],
        ),
        SpellMode::untargeted(
            "Each opponent sacrifices a creature token of their choice.",
            &[sacrifice(CREATURE_KIND, Some(true))],
        ),
        SpellMode::untargeted(
            "Each opponent sacrifices a planeswalker of their choice.",
            &[sacrifice(PLANESWALKER_KIND, None)],
        ),
    ]),
    ..CardRules::EMPTY
};
