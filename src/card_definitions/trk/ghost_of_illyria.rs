pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(1, TargetRule::OTHER_NONLAND_PERMANENT_YOU_CONTROL),
        program: &[Instruction::BlinkUntilEndStep { under_owner: true }],
    }],
    ..CardRules::EMPTY
};
