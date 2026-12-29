pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::FIRST_STRIKE.union(Keywords::MENACE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::InstantSorceryOrdinal(1),
            ordinal: None,
        },
        &[
            Instruction::CastHandFreeSharingCastType,
            Instruction::IfOfferedCastCommitted { skip: 1 },
            Instruction::CreateTokensWithTemporaryKeywords {
                token: Card::from_catalogue_id(6072),
                amount: AmountValue::Fixed(1),
                keywords: Keywords::HASTE,
            },
        ],
    )],
    ..CardRules::EMPTY
};
