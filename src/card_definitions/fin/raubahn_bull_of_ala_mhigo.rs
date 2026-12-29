// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Ward,
            targets: TargetPlan::NONE,
            program: &[Instruction::CounterUnlessPayCosts {
                subject: CounterSubject::Related,
                costs: &[ResolutionCost {
                    life: Some(AmountValue::SourcePower),
                    ..ResolutionCost::FREE
                }],
                exile: false,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::Groups(&[
                TargetSpec::up_to(
                    1,
                    TargetRule::Filtered {
                        base: &TargetRule::your_permanent(ARTIFACT_KIND),
                        predicate: &TargetPredicate::Subtype("Equipment"),
                    },
                ),
                TargetSpec::one(TargetRule::Filtered {
                    base: &TargetRule::CREATURE,
                    predicate: &TargetPredicate::Attacking,
                }),
            ]),
            program: &[Instruction::AttachEquipmentByGroups {
                equipment: 0,
                recipient: 1,
            }],
        },
    ],
    ..CardRules::EMPTY
};
