pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(1)),
        &[Instruction::ReturnTargets(ReturnSpec::OWNER)],
    ),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfDiscarded,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayPayMana {
                    cost: ManaCost {
                        generic: 0,
                        colored: [0, 0, 1, 0, 0, 0],
                    },
                    skip: 1,
                },
                Instruction::Reflexive { ability: 1 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::in_your_graveyard(1)),
            program: &[Instruction::ReturnToHand],
        },
    ],
    ..CardRules::EMPTY
};
