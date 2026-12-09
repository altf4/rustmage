pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokens {
                token: Card::from_catalogue_id(6071),
                amount: 2,
                tapped: false,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Convoke,
                ordinal: None,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::DamagePlayersAndProtectedBattles {
                players: PlayerSet::Opponent,
                amount: 1,
            }],
        },
    ],
    ..CardRules::EMPTY
};
