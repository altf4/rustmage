pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::opposing_permanent(1 | PLANESWALKER_KIND)),
        program: &[Instruction::ExileUntilSourceLeaves(ExileFollowUp::None)],
    }],
    ..CardRules::EMPTY
};
