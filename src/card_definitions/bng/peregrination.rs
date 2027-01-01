pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::search(SearchSpec {
                filter: SearchFilter::BasicLand,
                maximum: 2,
                reveal: true,
                tapped: true,
                destination: SearchDestination::BattlefieldThenHand { battlefield: 1 },
            }),
            Instruction::scry(1),
        ],
    ),
    ..CardRules::EMPTY
};
