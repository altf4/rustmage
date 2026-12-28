pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CardDrawn {
            relation: CastRelation::You,
            ordinal: None,
        },
        targets: one(TargetRule::Player {
            opponent_only: false,
        }),
        program: &[
            Instruction::May { skip: 1 },
            Instruction::Mill(PlayerSet::Targeted, MillAmount::Fixed(1)),
        ],
    }],
    ..CardRules::EMPTY
};
