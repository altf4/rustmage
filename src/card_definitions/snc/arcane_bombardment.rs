// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::InstantSorceryOrdinal(1),
            ordinal: None,
        },
        &[
            Instruction::ExileRandomGraveyardCardLinked(SearchFilter::Kinds(INSTANT_OR_SORCERY)),
            Instruction::CopyLinkedExileCardsCastFree,
        ],
    )],
    ..CardRules::EMPTY
};
