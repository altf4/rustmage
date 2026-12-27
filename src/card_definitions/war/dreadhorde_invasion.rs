// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::Upkeep,
                relation: CastRelation::You,
                guard: StepGuard::Always,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::LoseLife(PlayerSet::Controller, 1),
                Instruction::EnsureArmy {
                    player: PlayerSet::Controller,
                    token: Card::from_catalogue_id(11159),
                },
                Instruction::Amass {
                    player: PlayerSet::Controller,
                    amount: AmountValue::Fixed(1),
                    subtype: &["Zombie"],
                    remember: false,
                },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::ControlledCreatureAttacksMatching {
                filter: CreatureFilter {
                    relation: 0,
                    other: false,
                    subtype: Some("Zombie"),
                    keyword: Keywords::NONE,
                    attacking: false,
                    tokens: Some(true),
                    artifact: false,
                },
                power_min: 6,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::GrantKeywords {
                subject: Subject::Entering,
                keywords: Keywords::LIFELINK,
            }],
        },
    ],
    ..CardRules::EMPTY
};
