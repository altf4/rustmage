// Gated direct Oracle behavior; ward payer is captured when the target is acquired.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Ward,
            &[Instruction::CounterRelatedUnlessDiscard { alternative: None }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Enters {
                relation: CastRelation::Opponent,
                other: false,
                predicate: EntryPredicate::kinds(CREATURE_KIND),
            },
            &[Instruction::damage_players(PlayerSet::EventPlayer, 1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::OpponentLoyaltyAbilityActivated,
            &[Instruction::damage_players(PlayerSet::EventPlayer, 1)],
        ),
    ],
    ..CardRules::EMPTY
};
