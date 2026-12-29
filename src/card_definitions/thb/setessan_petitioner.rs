pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::Stat(StatValue::Devotion(ChoiceColor::Green)),
        )],
    }],
    ..CardRules::EMPTY
};
