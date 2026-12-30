pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: &[Instruction::damage(6)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: one(TargetRule::opposing_permanent(ARTIFACT_KIND)),
            program: &[Instruction::DESTROY],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::AddMana(ManaProduction::colored(
                ChoiceColor::Red,
                1,
            ))],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 4 },
            &[Instruction::AddMana(ManaProduction::colored(
                ChoiceColor::Red,
                1,
            ))],
        ),
    ],
    ..CardRules::EMPTY
};
