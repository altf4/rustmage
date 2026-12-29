// Complete typed Oracle behavior; see paired source provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::HASTE,
    triggers: &[
        TriggeredAbility::ward::<1>(),
        TriggeredAbility::untargeted(
            TriggerCondition::ManaSpent {
                minimum: 0,
                increment: false,
                event: &TriggerCondition::SpellCast {
                    relation: CastRelation::You,
                    filter: CastFilter::InstantSorcery,
                    ordinal: None,
                },
            },
            &[
                Instruction::grow(Subject::Source, 1, 1),
                Instruction::IfManaSpent {
                    minimum: Some(5),
                    maximum: None,
                    skip: 1,
                },
                Instruction::CreateCopyToken {
                    subject: Subject::Source,
                    amount: 1,
                },
            ],
        ),
    ],
    ..CardRules::EMPTY
};
