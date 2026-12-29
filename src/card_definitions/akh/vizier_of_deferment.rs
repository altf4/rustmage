pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::CREATURE),
        program: &[
            Instruction::IfLiveTarget {
                predicate: LiveTargetPredicate::AttackedOrBlockedThisTurn,
                skip: 2,
            },
            Instruction::May { skip: 1 },
            Instruction::BlinkUntilEndStep { under_owner: true },
        ],
    }],
    ..CardRules::EMPTY
};
