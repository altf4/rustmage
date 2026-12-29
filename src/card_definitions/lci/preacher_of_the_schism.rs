// Both independent life comparisons are captured when the attacker is declared.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfAttacksPlayerWithMostLife,
            &[Instruction::create_tokens(Card::from_catalogue_id(5575), 1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::When {
                guard: StepGuard::at_least(StatValue::ControllerHasMostLife, 1),
                event: &TriggerCondition::SelfAttacks,
            },
            &[Instruction::draw(1), Instruction::lose_life(1)],
        ),
    ],
    ..CardRules::EMPTY
};
