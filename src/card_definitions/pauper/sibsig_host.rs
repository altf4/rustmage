pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 6),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::mill(PlayerSet::Each, 3)],
    }],
    ..CardRules::EMPTY
};
