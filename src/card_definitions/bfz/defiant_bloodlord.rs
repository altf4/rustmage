pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LifeGained {
            first_only: false,
            own_turn: false,
        },
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::LoseLife(
            PlayerSet::Targeted,
            AmountValue::LifeEventAmount,
        )],
    }],
    ..CardRules::EMPTY
};
