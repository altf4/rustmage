pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::damage_players(PlayerSet::Opponent, 2),
            Instruction::gain_life(2),
        ],
    }],
    ..CardRules::EMPTY
};
