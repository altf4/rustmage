pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(object(2))),
    aura: Some(AuraSpec::LAND),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::When {
            guard: StepGuard::AttachedControllerTurn,
            event: &TriggerCondition::AtStep {
                step: TriggerStep::Upkeep,
                relation: CastRelation::Any,
                guard: StepGuard::Always,
            },
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayCostsFor {
                players: PlayerSet::Active,
                costs: &[
                    ResolutionCost {
                        mana: generic(1),
                        ..ResolutionCost::FREE
                    },
                    ResolutionCost {
                        life: Some(AmountValue::Fixed(1)),
                        ..ResolutionCost::FREE
                    },
                ],
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::DestroyAttached,
        ],
    }],

    ..CardRules::EMPTY
};
