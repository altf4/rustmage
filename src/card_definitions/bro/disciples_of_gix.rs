pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Search(SearchSpec {
            filter: SearchFilter::Artifact,
            maximum: 3,
            destination: SearchDestination::Graveyard,
            tapped: false,
            reveal: false,
        })],
    }],
    ..CardRules::EMPTY
};
