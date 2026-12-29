pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::DAMAGE_TO_OPPONENT,
        targets: TargetPlan::NONE,
        program: &[Instruction::mill(PlayerSet::DamagedPlayer, 1)],
    }],
    ..CardRules::EMPTY
};
