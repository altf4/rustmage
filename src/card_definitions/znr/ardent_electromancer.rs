pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::AddManaScaled {
            color: ChoiceColor::Red,
            amount: AmountValue::Stat(StatValue::PartySize),
        }],
    }],
    ..CardRules::EMPTY
};
