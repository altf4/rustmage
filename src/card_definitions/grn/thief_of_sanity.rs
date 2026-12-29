pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[Instruction::SelectPlayerLibraryFaceDownCast {
            player: PlayerSet::DamagedPlayer,
            look: 3,
        }],
    )],

    ..CardRules::EMPTY
};
