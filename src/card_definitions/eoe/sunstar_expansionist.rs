pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                guard: StepGuard::Expression {
                    value: StatValue::OpponentControlsMoreLands,
                    minimum: Some(1),
                    maximum: None,
                },
                event: &TriggerCondition::SelfEnters,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card(5238), 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::LandEntersYou,
            targets: TargetPlan::NONE,
            program: &[Instruction::grow(Subject::Source, 1, 0)],
        },
    ],
    ..CardRules::EMPTY
};
