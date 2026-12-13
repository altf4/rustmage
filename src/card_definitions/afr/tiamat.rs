pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersIfCastByController,
        targets: TargetPlan::NONE,
        program: &[Instruction::SearchDifferentNames(SearchSpec {
            filter: SearchFilter::AllOf(&[
                SearchFilter::Subtype("Dragon"),
                SearchFilter::NotNamed("Tiamat"),
            ]),
            maximum: 5,
            destination: SearchDestination::Hand,
            tapped: false,
            reveal: true,
        })],
    }],

    ..CardRules::EMPTY
};
