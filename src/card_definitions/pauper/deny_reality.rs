pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(object(0)), &[Instruction::ReturnToHand]),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCast,
        targets: TargetPlan::NONE,
        program: &[Instruction::Cascade],
    }],
    ..CardRules::EMPTY
};
