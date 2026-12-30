pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OTHER_CREATURE_YOU_CONTROL),
        program: &[
            Instruction::may(1),
            Instruction::BlinkImmediately {
                counter: None,
                tapped: false,
            },
        ],
    }],
    ..CardRules::EMPTY
};
