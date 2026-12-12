// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::InstantSorceryOrdinal(1),
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ExileRandomGraveyardCardLinked(SearchFilter::Kinds(4 | 8)),
            Instruction::CopyLinkedExileCardsCastFree,
        ],
    }],
    ..CardRules::EMPTY
};
