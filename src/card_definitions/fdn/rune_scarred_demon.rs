pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Single(TargetSpec::NONE),
        program: &[Instruction::search_required(SearchSpec {
            filter: SearchFilter::Any,
            maximum: 1,
            destination: SearchDestination::Hand,
            tapped: false,
            reveal: false,
        })],
    }],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
