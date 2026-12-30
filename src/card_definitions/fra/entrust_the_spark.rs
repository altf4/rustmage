// Authored from pinned Oracle and complete XMage source; awaiting rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::may_sacrifice(
                SacrificeFilter {
                    kinds: PLANESWALKER_KIND,
                    ..SacrificeFilter::ANY
                },
                1,
            ),
            Instruction::search(SearchSpec::to_battlefield(
                SearchFilter::Kinds(PLANESWALKER_KIND),
                1,
                false,
            )),
        ],
    ),
    ..CardRules::EMPTY
};
