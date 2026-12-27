pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,

    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: one(TargetRule::Player {
            opponent_only: true,
        }),
        program: &[
            Instruction::Mill(PlayerSet::Targeted, MillAmount::Fixed(3)),
            Instruction::DrawScaled(
                PlayerSet::Controller,
                AmountValue::MilledGraveyardCardKinds(2),
            ),
        ],
    }],
    ..CardRules::EMPTY
};
