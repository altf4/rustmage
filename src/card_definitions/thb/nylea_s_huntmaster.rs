pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::creature_you_control()),
        program: &[Instruction::Grow {
            subject: Subject::Targets,
            amount: AmountValue::Devotion(ChoiceColor::Green),
            power: 1,
            toughness: 0,
        }],
    }],
    ..CardRules::EMPTY
};
