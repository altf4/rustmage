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
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::ControlledBy {
                    players: PlayerSet::Targeted,
                    kinds: 0,
                },
                predicates: &[TargetPredicate::WithoutKinds(LAND_KIND)],
                effect: BattlefieldGroupEffect::TapAndSkipNextUntap,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: one(TargetRule::opposing_permanent(0)),
            program: &[
                Instruction::GainControl {
                    subject: Subject::Targets,
                    controller: PlayerSet::Controller,
                },
                Instruction::Untap(Subject::Targets),
            ],
        },
    ],
    ..CardRules::EMPTY
};
