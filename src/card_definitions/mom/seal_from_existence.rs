pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::ward::<3>(),
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::Object(ObjectTarget {
                nonland: true,
                ..ObjectTarget::OPPONENTS
            })),
            program: &[Instruction::ExileUntilSourceLeaves(ExileFollowUp::None)],
        },
    ],
    ..CardRules::EMPTY
};
