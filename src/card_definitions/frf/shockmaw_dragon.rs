pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[Instruction::damage_group(
            BattlefieldGroup::ControlledBy {
                players: PlayerSet::DamagedPlayer,
                kinds: CREATURE_KIND,
            },
            AmountValue::Fixed(1),
        )],
    )],
    ..CardRules::EMPTY
};
