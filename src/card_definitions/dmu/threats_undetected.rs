pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SearchDistinctPowers(SearchSpec {
            filter: SearchFilter::Creature,
            maximum: 4,
            destination: SearchDestination::OpponentChosenShuffleRestHand { shuffle: 2 },
            tapped: false,
            reveal: true,
        })],
    ),
    ..CardRules::EMPTY
};
