pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Emblem,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_CREATURE_ENTERS,
        targets: one(TargetRule::CREATURE),
        program: &[
            Instruction::may(1),
            Instruction::FightEventCreatureWithTarget(0),
        ],
    }],
    ..CardRules::EMPTY
};
