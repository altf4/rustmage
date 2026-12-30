// Complete Oracle and pinned XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card(5302),
            amount: AmountValue::Stat(StatValue::Count(CountFilter::battlefield(
                CastRelation::Opponent,
                ARTIFACT_KIND,
            ))),
            tapped: true,
        }]),
        TriggeredAbility::untargeted(
            TriggerCondition::TreasureManaSpent(&TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Any,
                ordinal: None,
            }),
            &[Instruction::draw(1), Instruction::lose_life(1)],
        ),
    ],
    ..CardRules::EMPTY
};
