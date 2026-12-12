pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Player {
        opponent_only: false,
    }))),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::When {
            guard: StepGuard::EnchantedPlayerTurn,
            event: &TriggerCondition::AtStep {
                step: TriggerStep::Upkeep,
                relation: CastRelation::Any,
                guard: StepGuard::Always,
            },
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::LoseLife(PlayerSet::EventPlayer, 1),
            Instruction::GainLife(PlayerSet::Controller, 1),
        ],
    }],
    extras: &CardExtras {
        transforming_double_face: true,
        bound_face: Some(DayNight::Day),
        enchant_player: true,
        as_transform: Some(AsTransformEffect::AttachToPlayer),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
