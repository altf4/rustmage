pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfEnters,
            guard: StepGuard::Expression {
                value: StatValue::OpponentControlsMoreLands,
                minimum: Some(1),
                maximum: None,
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::search(SearchSpec::to_battlefield(
            SearchFilter::AllOf(&[SearchFilter::BasicLand, SearchFilter::Subtype("Plains")]),
            1,
            true,
        ))],
    }],

    ..CardRules::EMPTY
};
