// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::RIOT,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::If {
                guard: StepGuard::Threshold {
                    value: StepValue::Hand,
                    minimum: Some(1),
                    maximum: None,
                },
                skip: 3,
            },
            Instruction::May { skip: 2 },
            Instruction::discard(1),
            Instruction::draw(1),
        ],
    }],
    ..CardRules::EMPTY
};
