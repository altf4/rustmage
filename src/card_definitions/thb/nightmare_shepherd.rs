pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureDies {
            relation: CastRelation::You,
            other: true,
            nontoken: true,
            subtype: None,
        },
        targets: TargetPlan::NONE,
        // Only the exact graveyard card is paid, using the same death-copy receipt as Kinzu.
        program: &[Instruction::MayPayLifeExileDeathAndCopy {
            life: 0,
            exceptions: &CopyExceptions {
                base: Some((1, 1)),
                nightmare: true,
                ..CopyExceptions::NONE
            },
        }],
    }],
    ..CardRules::EMPTY
};
