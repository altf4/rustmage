pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card(10346), 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: one(TargetRule::Player {
                opponent_only: true,
            }),
            program: &[Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::ControlledBy {
                    players: PlayerSet::Targeted,
                    kinds: 0,
                },
                predicates: &[TargetPredicate::WithoutKinds(2)],
                effect: BattlefieldGroupEffect::TapAndSkipNextUntap,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 0,
                relation: 1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
            program: &[
                Instruction::GainControl {
                    subject: Subject::Targets,
                    controller: PlayerSet::Controller,
                },
                Instruction::Untap,
            ],
        },
    ],
    ..CardRules::EMPTY
};
