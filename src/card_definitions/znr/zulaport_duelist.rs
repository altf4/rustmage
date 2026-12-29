pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(1, TargetRule::CREATURE),
        program: &[
            Instruction::grow(Subject::Targets, -2, 0),
            Instruction::Mill(PlayerSet::TargetController, MillAmount::Fixed(2)),
        ],
    }],
    ..CardRules::EMPTY
};
