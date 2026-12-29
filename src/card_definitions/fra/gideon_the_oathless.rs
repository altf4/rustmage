// Gated direct Oracle behavior; ward payer is captured when the target is acquired.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Ward,
            targets: TargetPlan::NONE,
            program: &[Instruction::CounterRelatedUnlessDiscard],
        },
        TriggeredAbility {
            condition: TriggerCondition::Enters {
                relation: CastRelation::Opponent,
                other: false,
                predicate: EntryPredicate::kinds(CREATURE_KIND),
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::damage_players(PlayerSet::EventPlayer, 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::OpponentLoyaltyAbilityActivated,
            targets: TargetPlan::NONE,
            program: &[Instruction::damage_players(PlayerSet::EventPlayer, 1)],
        },
    ],
    ..CardRules::EMPTY
};
