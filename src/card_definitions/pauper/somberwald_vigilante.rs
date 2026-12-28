pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBecomesBlockedByCreature,
        targets: TargetPlan::NONE,
        program: &[Instruction::DamageToEventObject {
            amount: AmountValue::Fixed(1),
            remember_subtype: None,
        }],
    }],
    ..CardRules::EMPTY
};
