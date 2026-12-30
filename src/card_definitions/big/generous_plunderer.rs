// Complete Oracle body authored from the paired pinned XMage source.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::MENACE,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_UPKEEP,
            &[
                Instruction::may(1),
                Instruction::CreateTokensReflexive {
                    token: Card(5302),
                    amount: 1,
                    ability: 1,
                },
            ],
        ),
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::CreateTokens {
                players: PlayerSet::Targeted,
                token: Card(5302),
                amount: AmountValue::Fixed(1),
                tapped: true,
            }],
        },
        TriggeredAbility::attacks(&[Instruction::DamagePlayers(
            PlayerSet::Opponent,
            AmountValue::Stat(StatValue::Count(CountFilter::battlefield(
                CastRelation::Opponent,
                ARTIFACT_KIND,
            ))),
        )]),
    ],
    ..CardRules::EMPTY
};
