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
                        kinds: CREATURE_KIND | ARTIFACT_KIND,
                        other: true,
                        ..ObjectTarget::YOURS
                    }),
                ),
                TargetSpec::up_to(
                    1,
                    TargetRule::Object(ObjectTarget {
                        kinds: CREATURE_KIND | ARTIFACT_KIND,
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
            program: &[Instruction::counter_unless_pay(CounterSubject::Related, 1)],
        },
    ],
    ..CardRules::EMPTY
};
