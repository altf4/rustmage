pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::up_to(
                1,
                TargetRule::Filtered {
                    base: &TargetRule::Object(ObjectTarget {
                        nonland: true,
                        max_mana: 4,
                        ..ObjectTarget::OPPONENTS
                    }),
                    predicate: &TargetPredicate::Nontoken,
                },
            ),
            program: &[Instruction::ExileTargetsLinkedToSource],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfLeaves,
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateSizedTokensForLinkedExileOwners { token: Card(9598) }],
        },
    ],
    ..CardRules::EMPTY
};
