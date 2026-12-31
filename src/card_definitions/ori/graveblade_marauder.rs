// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[Instruction::LoseLife(
            PlayerSet::DamagedPlayer,
            AmountValue::Stat(StatValue::Count(CountFilter::in_your_graveyard(
                CREATURE_KIND,
            ))),
        )],
    )],
    ..CardRules::EMPTY
};
