// Direct typed behavior from complete Oracle and pinned XMage implementations.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::RememberOwnSacrifice,
            Instruction::sacrifice(
                PlayerSet::Each,
                SacrificeFilter {
                    kinds: CREATURE_KIND | PLANESWALKER_KIND,
                    ..SacrificeFilter::ANY
                },
                1,
            ),
            Instruction::RecoverAnotherPermanent,
        ],
    ),
    ..CardRules::EMPTY
};
