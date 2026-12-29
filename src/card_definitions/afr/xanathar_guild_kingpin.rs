pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 6),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_UPKEEP,
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::GrantTargetOpponentLibraryTopPlayUntilEndTurn],
    }],

    ..CardRules::EMPTY
};
