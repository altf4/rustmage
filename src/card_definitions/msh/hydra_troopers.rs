// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::Count(CountFilter::in_your_graveyard(1)),
                    minimum: Some(2),
                    maximum: None,
                },
                skip: 2,
            },
            Instruction::create_tapped_tokens(Card(5312), 1),
            Instruction::Skip(1),
            Instruction::mill(PlayerSet::Controller, 2),
        ],
    }],
    ..CardRules::EMPTY
};
