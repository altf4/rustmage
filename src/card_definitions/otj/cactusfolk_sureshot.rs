pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::REACH,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Ward,
            targets: TargetPlan::NONE,
            program: &[Instruction::CounterUnlessPay {
                cost: generic(2),
                subject: CounterSubject::Related,
                exile: false,
                unpaid_skip: 0,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::BeginCombat,
                relation: CastRelation::You,
                guard: StepGuard::Always,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::YOUR_OTHER_CREATURES,
                predicates: &[TargetPredicate::PowerAtLeast(4)],
                effect: BattlefieldGroupEffect::Grant(Keywords::TRAMPLE.union(Keywords::HASTE)),
            }],
        },
    ],
    ..CardRules::EMPTY
};
