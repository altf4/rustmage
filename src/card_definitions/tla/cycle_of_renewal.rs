// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::sacrifice(PlayerSet::Controller, SacrificeFilter::LAND, 1),
            Instruction::search(SearchSpec::to_battlefield(SearchFilter::BasicLand, 2, true)),
        ],
    ),
    ..CardRules::EMPTY
};
