pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 6),
    keywords: Keywords::FLYING.union(Keywords::DOUBLE_STRIKE),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_CREATURE_COMBAT_DAMAGE_TO_PLAYER,
            &[Instruction::GainLifeForDamageEventPlayers],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::at_least(
                    StatValue::ControllerLifeAboveStarting { minimum: 15 },
                    1,
                ),
                event: &TriggerCondition::YOUR_END_STEP,
            },
            &[Instruction::LoseGame(PlayerSet::PlayersAttackedBySource)],
        ),
    ],
    ..CardRules::EMPTY
};
