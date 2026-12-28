pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::Any),
            program: &[Instruction::damage(3), Instruction::gain_life(3)],
        },
        TriggeredAbility {
            condition: TriggerCondition::OpponentAttacksControlledPlaneswalker,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::damage_players(PlayerSet::EventPlayer, 2),
                Instruction::gain_life(2),
            ],
        },
    ],
    ..CardRules::EMPTY
};
