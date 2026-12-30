const LAND: SacrificeFilter = SacrificeFilter::LAND;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::sacrifice(PlayerSet::Controller, LAND, 1),
            Instruction::search(SearchSpec::to_battlefield(SearchFilter::BasicLand, 2, true)),
        ],
    ),
    ..CardRules::EMPTY
};
