pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokensAttacking {
            token: Card(5237),
            amount: AmountValue::Fixed(1),
            tapped: true,
        }],
    }],
    ..CardRules::EMPTY
};
