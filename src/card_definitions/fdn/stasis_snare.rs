pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::ExileUntilSourceLeaves(ExileFollowUp::None)],
    }],
    keywords: Keywords::FLASH,
    ..CardRules::EMPTY
};
