pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 7),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(StatValue::ControlledTotalCreatureToughness, 10),
            event: &TriggerCondition::YOUR_END_STEP,
        },
        &[
            Instruction::draw(1),
            Instruction::If {
                guard: StepGuard::at_least(StatValue::ControlledTotalCreatureToughness, 20),
                skip: 1,
            },
            Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::UNTAP,
            ),
            Instruction::If {
                guard: StepGuard::at_least(StatValue::ControlledTotalCreatureToughness, 40),
                skip: 1,
            },
            Instruction::LoseLifeFraction {
                players: PlayerSet::Opponent,
                fraction: LifeFraction::HalfRoundedUp,
            },
        ],
    )],
    ..CardRules::EMPTY
};
