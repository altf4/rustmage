// Direct typed behavior; complete Oracle body and pinned XMage sources reviewed.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(
            1,
            TargetRule::Object(ObjectTarget {
                nonland: true,
                ..ObjectTarget::OPPONENTS
            }),
        ),
        program: &[
            Instruction::ExileUntilSourceLeaves(ExileFollowUp::None),
            Instruction::gain_life(2),
        ],
    }],
    ..CardRules::EMPTY
};
