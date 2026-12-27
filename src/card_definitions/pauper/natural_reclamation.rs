pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(object(48)), &[Instruction::Destroy]),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCast,
        targets: TargetPlan::NONE,
        program: &[Instruction::Cascade],
    }],
    ..CardRules::EMPTY
};
