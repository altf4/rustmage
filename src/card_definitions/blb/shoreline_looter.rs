pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::CANT_BE_BLOCKED,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[
            Instruction::draw(1),
            Instruction::If {
                guard: StepGuard::at_most(StatValue::GRAVEYARD_CARDS, 6),
                skip: 1,
            },
            Instruction::discard(1),
        ],
    )],
    ..CardRules::EMPTY
};
