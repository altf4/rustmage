pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule {
            nontoken: true,
            ..DepartureRule::YOUR_OTHER_CREATURE_DIES
        }),
        &[Instruction::MayPayLifeExileDeathAndCopy {
            life: 2,
            exceptions: &CopyExceptions {
                base: Some((1, 1)),
                add_toxic: 1,
                ..CopyExceptions::NONE
            },
        }],
    )],
    ..CardRules::EMPTY
};
