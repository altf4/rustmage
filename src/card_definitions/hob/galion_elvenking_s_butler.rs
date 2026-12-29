pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::up_to(1, TargetRule::OTHER_CREATURE_YOU_CONTROL),
        program: &[Instruction::SetBaseStatsFromSource {
            subject: Subject::Targets,
        }],
    }],
    ..CardRules::EMPTY
};
