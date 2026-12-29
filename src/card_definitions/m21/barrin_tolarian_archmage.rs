pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::up_to(
                1,
                TargetRule::Object(ObjectTarget {
                    kinds: 1 | PLANESWALKER_KIND,
                    other: true,
                    ..ObjectTarget::ANY
                }),
            ),
            program: &[Instruction::RETURN_TO_HAND],
        },
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                guard: StepGuard::PermanentReturnedToYourHandThisTurn,
                event: &TriggerCondition::AtStep {
                    step: TriggerStep::End,
                    relation: CastRelation::You,
                    guard: StepGuard::Always,
                },
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::draw(1)],
        },
    ],
    ..CardRules::EMPTY
};
