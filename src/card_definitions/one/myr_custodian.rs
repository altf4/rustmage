pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::scry(2),
            Instruction::MayForPlayer {
                player: PlayerSet::Opponent,
                skip: 1,
            },
            Instruction::ScryForPlayer {
                player: PlayerSet::Opponent,
                amount: 1,
            },
        ],
    }],
    ..CardRules::EMPTY
};
