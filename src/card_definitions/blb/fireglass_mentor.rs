pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::When {
            guard: StepGuard::SecondMainPhase,
            event: &TriggerCondition::InterveningIf {
                guard: StepGuard::OpponentLostLife,
                event: &TriggerCondition::YOUR_SECOND_MAIN,
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ExileTopChoosePlay {
            amount: AmountValue::Fixed(2),
            next_turn: false,
        }],
    }],
    ..CardRules::EMPTY
};
