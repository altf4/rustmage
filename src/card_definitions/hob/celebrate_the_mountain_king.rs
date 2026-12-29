// Direct typed behavior from the complete Oracle body and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::up_to(
                1,
                TargetRule::Object(ObjectTarget {
                    nonland: true,
                    ..ObjectTarget::OPPONENTS
                }),
            ),
            program: &[Instruction::ExileUntilSourceLeaves(ExileFollowUp::None)],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::Recruit { token: Card(5241) }],
        },
    ],
    ..CardRules::EMPTY
};
