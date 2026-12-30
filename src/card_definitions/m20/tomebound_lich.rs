pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::DEATHTOUCH.union(Keywords::LIFELINK),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::draw(1), Instruction::discard(1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
            &[Instruction::draw(1), Instruction::discard(1)],
        ),
    ],
    ..CardRules::EMPTY
};
