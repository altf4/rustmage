pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::RevealTargetHandExileNonland],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfLeaves,
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::Draw(
                PlayerSet::Targeted,
                AmountValue::Fixed(1),
            )],
        },
    ],
    ..CardRules::EMPTY
};
