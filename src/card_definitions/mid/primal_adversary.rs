pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::TRAMPLE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::PayRepeatedManaReflexive {
                ability: 1,
                unit: ManaCost {
                    generic: 1,
                    colored: [0, 0, 0, 0, 1, 0],
                },
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::up_to(usize::MAX, TargetRule::your_permanent(LAND_KIND)),
            program: &[
                Instruction::UpToTargets(AmountValue::ChosenX),
                Instruction::PutCounters {
                    subject: Subject::Source,
                    kind: CounterKind::PlusOne,
                    amount: AmountValue::ChosenX,
                },
                Instruction::AnimateTargets(AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Additional(&["Wolf"]),
                    base: Some((3, 3)),
                    keywords: Keywords::HASTE,
                    duration: AnimationDuration::Permanent,
                }),
            ],
        },
    ],
    ..CardRules::EMPTY
};
