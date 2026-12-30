pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::discard_hand(PlayerSet::Controller),
            Instruction::search_required(SearchSpec {
                filter: SearchFilter::Any,
                maximum: 3,
                destination: SearchDestination::Hand,
                tapped: false,
                reveal: false,
            }),
        ],
    ),
    ..CardRules::EMPTY
};
