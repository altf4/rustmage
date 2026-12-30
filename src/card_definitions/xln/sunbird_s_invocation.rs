pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CastFromHand(&TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Any,
            ordinal: None,
        }),
        &[
            Instruction::RevealLibraryTopMayCastFreeUpTo(AmountValue::CastSpellManaValue),
            Instruction::BottomLookedLibraryRandom,
        ],
    )],
    ..CardRules::EMPTY
};
