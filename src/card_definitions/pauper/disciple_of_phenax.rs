pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::PLAYER),
        program: &[Instruction::RevealTargetHandSubsetDiscard(
            AmountValue::Stat(StatValue::Devotion(ChoiceColor::Black)),
        )],
    }],
    ..CardRules::EMPTY
};
