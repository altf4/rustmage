pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::LIFELINK,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_CREATURES_COMBAT_DAMAGE_TO_PLAYER_ONCE,
            &[Instruction::draw(1), Instruction::lose_life(1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::VoidActive,
                event: &TriggerCondition::YOUR_END_STEP,
            },
            &[Instruction::create_tokens(Card(5309), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
