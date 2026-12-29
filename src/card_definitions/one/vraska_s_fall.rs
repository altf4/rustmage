pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::sacrifice(
                PlayerSet::Opponent,
                SacrificeFilter {
                    kinds: CREATURE_KIND | PLANESWALKER_KIND,
                    ..SacrificeFilter::ANY
                },
                1,
            ),
            Instruction::AddPoison(PlayerSet::Opponent, 1),
        ],
    ),
    ..CardRules::EMPTY
};
