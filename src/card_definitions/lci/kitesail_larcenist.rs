pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::Groups(&[
                TargetSpec::up_to(
                    1,
                    TargetRule::Object(ObjectTarget {
                        kinds: 1 | 16,
                        other: true,
                        ..ObjectTarget::YOURS
                    }),
                ),
                TargetSpec::up_to(
                    1,
                    TargetRule::Object(ObjectTarget {
                        kinds: 1 | 16,
                        other: true,
                        ..ObjectTarget::OPPONENTS
                    }),
                ),
            ]),
            program: &[Instruction::MakeTargetsTreasureWhileSourceRemains],
        },
        TriggeredAbility {
            condition: TriggerCondition::Ward,
            targets: TargetPlan::NONE,
            program: &[Instruction::CounterUnlessPay {
                cost: generic(1),
                subject: CounterSubject::Related,
                exile: false,
                unpaid_skip: 0,
            }],
        },
    ],
    ..CardRules::EMPTY
};
