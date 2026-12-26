pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::Any),
            program: &[
                Instruction::Damage(3),
                Instruction::GainLife(PlayerSet::Controller, 3),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::OpponentAttacksControlledPlaneswalker,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::DamagePlayers(PlayerSet::EventPlayer, 2),
                Instruction::GainLife(PlayerSet::Controller, 2),
            ],
        },
    ],
    ..CardRules::EMPTY
};
