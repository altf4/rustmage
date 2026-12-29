pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 6),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::CardDrawn {
                relation: CastRelation::You,
                ordinal: None,
            },
            &[
                Instruction::may_pay(&[ResolutionCost::mana(generic(1))], 1),
                Instruction::Reflexive { ability: 1 },
            ],
        ),
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::may(1), Instruction::TapOrUntap],
        },
    ],
    ..CardRules::EMPTY
};
