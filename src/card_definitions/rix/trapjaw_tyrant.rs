pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDamaged,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::ExileUntilSourceLeaves(ExileFollowUp::None)],
    }],
    ..CardRules::EMPTY
};
