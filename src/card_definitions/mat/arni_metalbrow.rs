pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledCreatureAttacksOrEntersAttacking,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayMana {
                cost: ManaCost {
                    colored: [0, 0, 0, 1, 0, 0],
                    generic: 1,
                },
                skip: 1,
            },
            Instruction::PutHandCreatureAttackingBelowEventManaValue,
        ],
    }],
    ..CardRules::EMPTY
};
