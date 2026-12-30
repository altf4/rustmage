// Directly authored from the paired complete Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING.union(Keywords::DEATHTOUCH),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LifeLost {
            relation: CastRelation::Opponent,
        },
        &[Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::LifeEventAmount,
        )],
    )],
    ..CardRules::EMPTY
};
