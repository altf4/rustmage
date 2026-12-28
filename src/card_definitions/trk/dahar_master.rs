// Pinned Oracle and complete XMage class: the target is chosen only after sacrifice.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::may_sacrifice(
                    SacrificeFilter {
                        nonland: true,
                        other: true,
                        ..SacrificeFilter::ANY
                    },
                    1,
                ),
                Instruction::Reflexive { ability: 1 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::Any),
            program: &[Instruction::damage(2)],
        },
    ],
    ..CardRules::EMPTY
};
