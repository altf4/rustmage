// Complete Oracle body authored from the paired pinned XMage source.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Ward,
            &[Instruction::ward_costs(&[ResolutionCost {
                mana: generic(3),
                ..ResolutionCost::life(AmountValue::Fixed(3))
            }])],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Noncreature,
                ordinal: None,
            },
            &[Instruction::CreateTokensWithTemporaryKeywords {
                token: Card(5343),
                amount: AmountValue::CastSpellManaValue,
                keywords: Keywords::HASTE,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
