pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::OpponentPoisonCounters,
                    minimum: None,
                    maximum: Some(2),
                },
                skip: 1,
            },
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::Sacrifice,
                players: PlayerSet::Controller,
                filter: SacrificeFilter::CREATURE,
                amount: 1,
                optional_skip: None,
            },
        ],
    }],
    ..CardRules::EMPTY
};
