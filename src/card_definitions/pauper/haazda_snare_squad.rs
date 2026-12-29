pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[
            Instruction::MayPayMana {
                cost: ManaCost {
                    generic: 0,
                    colored: [1, 0, 0, 0, 0, 0],
                },
                skip: 1,
            },
            Instruction::Tap(Subject::Targets),
        ],
    }],
    ..CardRules::EMPTY
};
