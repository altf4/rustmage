// Directly authored from the complete Oracle body and paired pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::LifeLost {
                relation: CastRelation::Any,
            },
            &[Instruction::Mill(
                PlayerSet::EventPlayer,
                MillAmount::Amount(AmountValue::LifeEventAmount),
            )],
        ),
        TriggeredAbility::dies(&[Instruction::DrawForGraveyardsAtLeast(7)]),
    ],
    ..CardRules::EMPTY
};
