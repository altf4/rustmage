pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LifeGained {
            first_only: true,
            own_turn: false,
        },
        &[Instruction::surveil(1)],
    )],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
