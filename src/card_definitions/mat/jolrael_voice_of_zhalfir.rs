pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::BeginCombat,
                relation: CastRelation::You,
                guard: StepGuard::Always,
            },
            targets: TargetPlan::up_to(1, TargetRule::your_permanent(2)),
            program: &[Instruction::AnimateTargetsScaled {
                creature_types: AnimationCreatureTypes::Additional(&["Bird"]),
                colors: 2 | 16,
                size: AmountValue::Stat(StatValue::ControllerHandSize),
                keywords: Keywords::FLYING.union(Keywords::HASTE),
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::PlayerDamaged {
                subject: DamageSubject::Creatures {
                    filter: CreatureFilter::YOURS,
                    qualification: DamageQualification::AllKinds(2),
                },
                combat_only: true,
                opponent_only: false,
                one_or_more: false,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::draw(1)],
        },
    ],
    ..CardRules::EMPTY
};
