pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FIRST_STRIKE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfEnters,
            guard: StepGuard::at_least(StatValue::OpponentControlsMoreLands, 1),
        },
        &[
            Instruction::may(1),
            Instruction::search(SearchSpec::to_battlefield(
                SearchFilter::AllOf(&[SearchFilter::Land, SearchFilter::Subtype("Plains")]),
                1,
                false,
            )),
        ],
    )],
    ..CardRules::EMPTY
};
