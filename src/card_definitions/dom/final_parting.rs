pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::search_required(SearchSpec {
            filter: SearchFilter::Any,
            maximum: 2,
            destination: SearchDestination::ControllerChosenHandRestGraveyard,
            tapped: false,
            reveal: false,
        })],
    ),
    ..CardRules::EMPTY
};
