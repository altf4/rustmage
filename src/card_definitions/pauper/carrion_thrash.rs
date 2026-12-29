pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(TargetRule::Object(ObjectTarget {
            kinds: 1,
            other: true,
            ..ObjectTarget::YOUR_GRAVEYARD
        })),
        program: &[
            Instruction::MayPayMana {
                cost: ManaCost {
                    generic: 2,
                    colored: [0, 0, 0, 0, 0, 0],
                },
                skip: 1,
            },
            Instruction::RETURN_TO_HAND,
        ],
    }],
    ..CardRules::EMPTY
};
