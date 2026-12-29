pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLASH.union(Keywords::VIGILANCE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(usize::MAX, TargetRule::OTHER_CREATURE_YOU_CONTROL),
        program: &[Instruction::PhaseOut(Subject::Targets)],
    }],

    ..CardRules::EMPTY
};
