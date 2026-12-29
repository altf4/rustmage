pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING.union(Keywords::LIFELINK),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::PlayFromOutsideOwnHand(&TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Any,
            ordinal: None,
        }),
        &[
            Instruction::CastHandPermanentFreeUpTo(AmountValue::CastSpellManaValue),
            Instruction::IfOfferedCastCommitted { skip: 1 },
            Instruction::MayPutHandLand {
                tapped: false,
                skip: 0,
            },
        ],
    )],
    ..CardRules::EMPTY
};
