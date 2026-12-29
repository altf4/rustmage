pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::up_to(
                1,
                TargetRule::Object(ObjectTarget {
                    kinds: CREATURE_KIND | PLANESWALKER_KIND,
                    other: true,
                    ..ObjectTarget::ANY
                }),
            ),
            program: &[Instruction::RETURN_TO_HAND],
        },
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                guard: StepGuard::PermanentReturnedToYourHandThisTurn,
                event: &TriggerCondition::YOUR_END_STEP,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::draw(1)],
        },
    ],
    ..CardRules::EMPTY
};
