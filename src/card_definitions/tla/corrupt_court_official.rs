pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::discard_from(
            PlayerSet::Targeted,
            AmountValue::Fixed(1),
        )],
    }],
    ..CardRules::EMPTY
};
