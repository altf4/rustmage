// Full pinned Oracle/XMage: both payment contribution and the exact death trigger.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::CREW_SADDLE_PLUS_TWO,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
        program: &[Instruction::damage(1)],
    }],
    ..CardRules::EMPTY
};
