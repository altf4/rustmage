pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Require a sacrifice",
            targets: one(TargetRule::PLAYER),
            program: &[Instruction::sacrifice(
                PlayerSet::Targeted,
                SacrificeFilter {
                    kinds: CREATURE_KIND | PLANESWALKER_KIND,
                    ..SacrificeFilter::ANY
                },
                1,
            )],
        },
        SpellMode {
            text: "Create an Inkling",
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card::from_catalogue_id(8984), 1)],
        },
    ]),
    ..CardRules::EMPTY
};
