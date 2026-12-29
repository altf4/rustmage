// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::attacks(&[Instruction::DamagePlayers(
        PlayerSet::Opponent,
        AmountValue::Stat(StatValue::Count(CountFilter {
            exclude: CREATURE_KIND | LAND_KIND,
            ..CountFilter::in_your_graveyard(0)
        })),
    )])],
    ..CardRules::EMPTY
};
