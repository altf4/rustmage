pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[
        TriggeredAbility::PROWESS,
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: one(TargetRule::CREATURE),
            program: &[
                Instruction::IfLiveTarget {
                    predicate: LiveTargetPredicate::PowerLessThanSourcePower,
                    skip: 2,
                },
                Instruction::may(1),
                Instruction::RETURN_TO_HAND,
            ],
        },
    ],
    ..CardRules::EMPTY
};
