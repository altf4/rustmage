pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[Instruction::sacrifice(
            PlayerSet::DamagedPlayer,
            SacrificeFilter::CREATURE,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
