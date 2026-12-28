pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokensAttacking {
            token: Card::from_catalogue_id(5252),
            amount: AmountValue::Fixed(2),
            tapped: true,
        }],
    }],
    ..CardRules::EMPTY
};
