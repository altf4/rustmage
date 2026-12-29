// Complete pinned Oracle and XMage behavior; declared damage shares survive target loss.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::between(1, 3, TargetRule::Any),
        program: &[Instruction::DamageDivided {
            total: AmountValue::Fixed(3),
            remember_creatures: false,
        }],
    }],
    ..CardRules::EMPTY
};
