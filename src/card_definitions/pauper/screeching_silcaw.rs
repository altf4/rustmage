pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            event: &TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
            guard: StepGuard::at_least(StatValue::Count(CountFilter::controlled(ARTIFACT_KIND)), 3),
        },
        &[Instruction::mill(PlayerSet::DamagedPlayer, 4)],
    )],
    ..CardRules::EMPTY
};
