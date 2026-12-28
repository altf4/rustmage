pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 6),
    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::Opponent,
                filter: CastFilter::Any,
                ordinal: None,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokens {
                players: PlayerSet::CastingPlayer,
                token: Card::from_catalogue_id(5346),
                amount: AmountValue::Fixed(1),
                tapped: false,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacksDefendingPlayer,
            targets: TargetPlan::NONE,
            program: &[Instruction::GrowScaled {
                subject: Subject::Source,
                amount: AmountValue::EventPlayerStat(StatValue::Tokens(CountFilter {
                    zone: CountZone::Battlefield,
                    relation: 0,
                    kind: 0,
                    exclude: 0,
                    subtype: Some("Blood"),
                    basic: false,
                    other: false,
                    cards_only: false,
                })),
                power: 1,
                toughness: 0,
            }],
        },
    ],
    ..CardRules::EMPTY
};
