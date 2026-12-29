pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 7),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::Threshold {
                value: StepValue::TotalCreatureToughness,
                minimum: Some(10),
                maximum: None,
            },
            event: &TriggerCondition::AtStep {
                step: TriggerStep::End,
                relation: CastRelation::You,
                guard: StepGuard::Always,
            },
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::draw(1),
            Instruction::If {
                guard: StepGuard::Threshold {
                    value: StepValue::TotalCreatureToughness,
                    minimum: Some(20),
                    maximum: None,
                },
                skip: 1,
            },
            Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::UNTAP,
            ),
            Instruction::If {
                guard: StepGuard::Threshold {
                    value: StepValue::TotalCreatureToughness,
                    minimum: Some(40),
                    maximum: None,
                },
                skip: 1,
            },
            Instruction::LoseHalfLifeRoundedUp(PlayerSet::Opponent),
        ],
    }],
    ..CardRules::EMPTY
};
