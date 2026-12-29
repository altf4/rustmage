// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: &[Instruction::PermanentsDealFixedDamage {
                filters: &[BattlefieldFilter::YOUR_CREATURE],
                exclude_source: false,
                amount: 1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                event: &TriggerCondition::YOUR_END_STEP,
                guard: StepGuard::SourceUnsolved(&StepGuard::Expression {
                    value: StatValue::DistinctDeclaredAttackersThisTurn,
                    minimum: Some(3),
                    maximum: None,
                }),
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::SolveSource],
        },
    ],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ControlledCreatureKindBonus {
            other: false,
            kinds: 1,
            stats: Stats {
                power: 1,
                toughness: 0,
            },
        }],
    }],
    extras: &CardExtras {
        solved_static_groups: &[2],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
