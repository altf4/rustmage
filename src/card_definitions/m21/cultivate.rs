pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Search(SearchSpec {
            filter: SearchFilter::BasicLand,
            maximum: 2,
            destination: SearchDestination::BattlefieldThenHand { battlefield: 1 },
            tapped: true,
            reveal: true,
        })],
    ),
    ..CardRules::EMPTY
};
