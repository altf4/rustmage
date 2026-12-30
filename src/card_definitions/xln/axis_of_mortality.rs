pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_UPKEEP,
        targets: TargetPlan::exactly(2, TargetRule::PLAYER),
        program: &[
            Instruction::may_if(OptionalCondition::ExchangePlayerLifeTotals(0), 1),
            Instruction::ExchangeTargetPlayersLifeTotals(0),
        ],
    }],
    ..CardRules::EMPTY
};
