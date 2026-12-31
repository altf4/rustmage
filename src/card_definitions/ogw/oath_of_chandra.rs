pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: &[Instruction::damage(3)],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::PlaneswalkerEnteredThisTurn,
                event: &TriggerCondition::EACH_END_STEP,
            },
            &[Instruction::damage_players(PlayerSet::Opponent, 2)],
        ),
    ],
    ..CardRules::EMPTY
};
