// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[
            Instruction::BlinkImmediately {
                counter: None,
                tapped: false,
            },
            Instruction::AdditionalEndStepIfFirst,
        ],
    }],
    ..CardRules::EMPTY
};
