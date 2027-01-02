pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 6),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::WithoutSubtype("Demon"),
            }),
            program: &[Instruction::DESTROY],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::at_most(
                    StatValue::Count(CountFilter::in_your_graveyard(CREATURE_KIND)),
                    5,
                ),
                event: &TriggerCondition::YOUR_UPKEEP,
            },
            &[Instruction::sacrifice(
                PlayerSet::Controller,
                SacrificeFilter::CREATURE,
                1,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
