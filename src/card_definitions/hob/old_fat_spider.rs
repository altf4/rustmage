pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 7),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfTargeted {
            relation: CastRelation::Opponent,
            spells_only: false,
        },
        &[Instruction::draw(1)],
    )],
    keywords: Keywords::REACH.union(Keywords::NO_POWER_LE_TWO_BLOCKERS),
    ..CardRules::EMPTY
};
