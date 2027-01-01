pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::ToughnessAtLeast(3),
        }),
        program: &[
            Instruction::may(1),
            Instruction::ExileUntilSourceLeaves(ExileFollowUp::None),
        ],
    }],
    ..CardRules::EMPTY
};
