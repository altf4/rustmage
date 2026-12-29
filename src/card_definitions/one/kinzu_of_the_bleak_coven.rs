pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            nontoken: true,
            ..DepartureRule::YOUR_OTHER_CREATURE_DIES
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::MayPayLifeExileDeathAndCopy {
            life: 2,
            exceptions: &CopyExceptions {
                base: Some((1, 1)),
                add_toxic: 1,
                ..CopyExceptions::NONE
            },
        }],
    }],
    ..CardRules::EMPTY
};
