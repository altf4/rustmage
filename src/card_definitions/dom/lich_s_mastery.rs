pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::HEXPROOF,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CantLoseGame],
    }],
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::LifeGained {
                first_only: false,
                own_turn: false,
            },
            &[Instruction::Draw(
                PlayerSet::Controller,
                AmountValue::LifeEventAmount,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::LifeLost {
                relation: CastRelation::You,
            },
            &[Instruction::ExileOwnCardsOrControlledPermanentsRepeated(
                AmountValue::LifeEventAmount,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfLeaves,
            &[Instruction::LoseGame(PlayerSet::Controller)],
        ),
    ],
    ..CardRules::EMPTY
};
