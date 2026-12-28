// Authored from pinned Oracle and complete XMage source; awaiting rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::may_sacrifice(
                SacrificeFilter {
                    kinds: 64,
                    ..SacrificeFilter::ANY
                },
                1,
            ),
            Instruction::search(SearchSpec::to_battlefield(
                SearchFilter::Kinds(64),
                1,
                false,
            )),
        ],
    ),
    ..CardRules::EMPTY
};
