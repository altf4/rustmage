pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[Instruction::RevealUntilLandsToGraveyard {
            players: PlayerSet::DamagedPlayer,
            count: 4,
        }],
    )],
    ..CardRules::EMPTY
};
