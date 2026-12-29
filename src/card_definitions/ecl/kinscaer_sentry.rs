// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FIRST_STRIKE.union(Keywords::LIFELINK),
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::PutHandCreatureAttacking {
            maximum: AmountValue::Stat(StatValue::AttackingCreatures),
        },
    ])],
    ..CardRules::EMPTY
};
