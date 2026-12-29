pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Object(ObjectTarget {
            other: true,
            ..ObjectTarget::YOURS
        })),
        program: &[
            Instruction::May { skip: 1 },
            Instruction::BlinkImmediately {
                counter: None,
                tapped: false,
            },
        ],
    }],
    ..CardRules::EMPTY
};
