// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::FirstQualifiedCreature(CreatureCastQualifier::Human),
            ordinal: None,
        },
        &[Instruction::AddCastEntryCountersForControlledSubtypes {
            kind: CounterKind::PlusOne,
            subtypes: &["Dog", "Wolf"],
        }],
    )],
    activated: &[ActivatedAbility::TAP_ANY_COLOR],
    ..CardRules::EMPTY
};
