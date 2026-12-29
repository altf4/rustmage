pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
            &[Instruction::draw(2)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::EACH_END_STEP,
            &[Instruction::SacrificeSource],
        ),
    ],
    keywords: Keywords::HASTE.union(Keywords::TRAMPLE),
    ..CardRules::EMPTY
};
