pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Random(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::FightSource],
    }],
    ..CardRules::EMPTY
};
