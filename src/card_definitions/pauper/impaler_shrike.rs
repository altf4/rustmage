pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[
            Instruction::may_sacrifice(SacrificeFilter::SOURCE, 1),
            Instruction::draw(3),
        ],
    )],
    ..CardRules::EMPTY
};
