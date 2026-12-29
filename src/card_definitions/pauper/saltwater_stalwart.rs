pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceDealtDamageToOpponent,
        targets: one(TargetRule::PLAYER),
        program: &[Instruction::Draw(
            PlayerSet::Targeted,
            AmountValue::Fixed(1),
        )],
    }],
    ..CardRules::EMPTY
};
