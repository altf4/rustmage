pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Emblem,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LifeGained {
            first_only: false,
            own_turn: false,
        },
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::LoseGainedLife(PlayerSet::Targeted)],
    }],
    deck_limit: None,
    ..CardRules::EMPTY
};
