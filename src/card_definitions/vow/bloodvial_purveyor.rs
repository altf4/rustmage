pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 6),
    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::Opponent,
                filter: CastFilter::Any,
                ordinal: None,
            },
            &[Instruction::CreateTokens {
                players: PlayerSet::CastingPlayer,
                token: Card::from_catalogue_id(5346),
                amount: AmountValue::Fixed(1),
                tapped: false,
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfAttacksDefendingPlayer,
            &[Instruction::Grow {
                subject: Subject::Source,
                amount: AmountValue::EventPlayerStat(StatValue::Tokens(CountFilter {
                    subtype: Some("Blood"),
                    ..CountFilter::controlled(0)
                })),
                power: 1,
                toughness: 0,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
