// Direct typed Oracle behavior; full XMage source pinned in paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Ward,
            &[Instruction::ward_costs(&[ResolutionCost::life(
                AmountValue::Fixed(3),
            )])],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::InstantSorcery,
                ordinal: None,
            },
            &[
                Instruction::may_sacrifice(SacrificeFilter::ARTIFACT, 1),
                Instruction::COPY_SPELL,
            ],
        ),
    ],
    ..CardRules::EMPTY
};
