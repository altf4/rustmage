pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::NonbasicLandTappedForMana,
        &[Instruction::damage_players(PlayerSet::EventPlayer, 1)],
    )],
    ..CardRules::EMPTY
};
