pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLASH.union(Keywords::FLYING),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::PayRepeatedManaReflexive {
                ability: 1,
                unit: ManaCost {
                    generic: 1,
                    colored: [0, 1, 0, 0, 0, 0],
                },
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::up_to(
                usize::MAX,
                TargetRule::Object(ObjectTarget {
                    kinds: CREATURE_KIND | ARTIFACT_KIND | ENCHANTMENT_KIND,
                    other: true,
                    ..ObjectTarget::ANY
                }),
            ),
            program: &[
                Instruction::UpToTargets(AmountValue::ChosenX),
                Instruction::PutCounters {
                    subject: Subject::Source,
                    kind: CounterKind::PlusOne,
                    amount: AmountValue::ChosenX,
                },
                Instruction::PhaseOut(Subject::Targets),
            ],
        },
    ],
    ..CardRules::EMPTY
};
