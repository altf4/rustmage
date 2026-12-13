pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::PlayerDamaged {
                subject: DamageSubject::Source,
                combat_only: true,
                opponent_only: false,
                one_or_more: false,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::LoseLife(PlayerSet::DamagedPlayer, 1),
                Instruction::Mill(PlayerSet::DamagedPlayer, MillAmount::Fixed(1)),
                Instruction::GainLife(PlayerSet::Controller, 1),
                Instruction::Scry(1),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::AttackDeclared {
                minimum: 1,
                power_min: None,
                guard: StepGuard::Always,
            },
            targets: one(TargetRule::Creature),
            program: &[
                Instruction::MayPayMana {
                    cost: generic(2),
                    skip: 1,
                },
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::CANT_BE_BLOCKED,
                },
            ],
        },
    ],

    ..CardRules::EMPTY
};
