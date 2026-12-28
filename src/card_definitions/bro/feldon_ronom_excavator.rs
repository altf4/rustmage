pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDamaged,
        targets: TargetPlan::NONE,
        program: &[Instruction::ExileTopChoosePlayScaled {
            amount: AmountValue::DamageReceivedAmount,
            next_turn: true,
        }],
    }],
    keywords: Keywords::HASTE.union(Keywords::CANT_BLOCK),
    ..CardRules::EMPTY
};
