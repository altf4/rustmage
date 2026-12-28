pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::FirstSurveilThisTurn,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::damage_players(PlayerSet::Opponent, 1),
            Instruction::gain_life(1),
        ],
    }],
    ..CardRules::EMPTY
};
