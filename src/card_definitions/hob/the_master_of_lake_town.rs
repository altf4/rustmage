// Directly authored from the complete Oracle body and paired pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::LifeLost {
                relation: CastRelation::Any,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::Mill(
                PlayerSet::EventPlayer,
                MillAmount::Amount(AmountValue::LifeEventAmount),
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: TargetPlan::NONE,
            program: &[Instruction::DrawForGraveyardsAtLeast(7)],
        },
    ],
    ..CardRules::EMPTY
};
