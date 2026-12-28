// Directly authored from the complete pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::sacrifice(PlayerSet::Controller, SacrificeFilter::LAND, 2),
            Instruction::search(SearchSpec {
                filter: SearchFilter::BasicLand,
                maximum: 4,
                destination: SearchDestination::Battlefield,
                tapped: true,
                reveal: true,
            }),
        ],
    ),
    ..CardRules::EMPTY
};
