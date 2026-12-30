pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OTHER_CREATURE),
        program: &[
            Instruction::may(1),
            Instruction::DestroyTargetGainLifeIfDestroyed,
        ],
    }],
    ..CardRules::EMPTY
};
