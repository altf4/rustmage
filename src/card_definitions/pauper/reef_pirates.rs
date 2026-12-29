pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::DAMAGE_TO_OPPONENT,
        &[Instruction::mill(PlayerSet::DamagedPlayer, 1)],
    )],
    ..CardRules::EMPTY
};
