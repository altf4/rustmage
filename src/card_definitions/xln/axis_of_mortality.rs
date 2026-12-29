pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::Single(TargetSpec {
            rule: TargetRule::PLAYER,
            min: 2,
            max: 2,
        }),
        program: &[
            Instruction::may_if(OptionalCondition::ExchangePlayerLifeTotals(0), 1),
            Instruction::ExchangeTargetPlayersLifeTotals(0),
        ],
    }],
    ..CardRules::EMPTY
};
