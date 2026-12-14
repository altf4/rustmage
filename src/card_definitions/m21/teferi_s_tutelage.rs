pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::Draw(PlayerSet::Controller, 1),
                Instruction::Discard(PlayerSet::Controller, 1),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::CardDrawn {
                relation: CastRelation::You,
                ordinal: None,
            },
            targets: one(TargetRule::Player {
                opponent_only: true,
            }),
            program: &[Instruction::Mill(PlayerSet::Targeted, MillAmount::Fixed(2))],
        },
    ],
    ..CardRules::EMPTY
};
