pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::Draw(PlayerSet::Controller, 3),
                Instruction::GainLife(PlayerSet::Controller, 6),
                Instruction::create_tokens(Card(5344), 3),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::End,
                relation: CastRelation::You,
                guard: StepGuard::Always,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::Discard(PlayerSet::Controller, 1),
                Instruction::LoseLife(PlayerSet::Controller, 2),
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::Sacrifice,
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter::CREATURE,
                    amount: 1,
                    optional_skip: None,
                },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfLeaves,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::Discard(PlayerSet::Controller, 3),
                Instruction::LoseLife(PlayerSet::Controller, 6),
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::Sacrifice,
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter::CREATURE,
                    amount: 3,
                    optional_skip: None,
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};
