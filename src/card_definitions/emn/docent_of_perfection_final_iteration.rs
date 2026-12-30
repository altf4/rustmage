// Typed rules from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::FLYING,
    extras: &CardExtras::TRANSFORMING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            filter: CastFilter::InstantSorcery,
            relation: CastRelation::You,
            ordinal: None,
        },
        &[
            Instruction::create_tokens(Card::from_catalogue_id(18019), 1),
            Instruction::If {
                guard: StepGuard::at_least(
                    StatValue::Count(CountFilter {
                        subtype: Some("Wizard"),
                        ..CountFilter::controlled(0)
                    }),
                    3,
                ),
                skip: 1,
            },
            Instruction::TransformSource,
        ],
    )],
    ..CardRules::EMPTY
};
