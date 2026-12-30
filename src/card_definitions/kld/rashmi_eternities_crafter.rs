pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            filter: CastFilter::Any,
            relation: CastRelation::You,
            ordinal: Some(1),
        },
        &[Instruction::RevealLibraryTopSpellBelowManaValueElseHand(
            AmountValue::CastSpellManaValue,
        )],
    )],
    ..CardRules::EMPTY
};
