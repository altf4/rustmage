pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureDies {
            relation: CastRelation::You,
            other: true,
            nontoken: true,
            subtype: None,
        },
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
