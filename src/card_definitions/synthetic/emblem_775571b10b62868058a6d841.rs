pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Emblem,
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
    deck_limit: None,
    ..CardRules::EMPTY
};
