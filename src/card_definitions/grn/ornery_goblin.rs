pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBlocksOrBecomesBlockedByCreature,
        targets: TargetPlan::NONE,
        program: &[Instruction::DamageToEventObject {
            amount: AmountValue::Fixed(1),
            remember_subtype: None,
        }],
    }],
    ..CardRules::EMPTY
};
