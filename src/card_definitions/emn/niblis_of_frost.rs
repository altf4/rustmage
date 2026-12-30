// Typed rules from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::PROWESS,
        TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                filter: CastFilter::InstantSorcery,
                relation: CastRelation::You,
                ordinal: None,
            },
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: &[
                Instruction::Tap(Subject::Targets),
                Instruction::PreventNextControllerUntap(Subject::Targets),
            ],
        },
    ],
    ..CardRules::EMPTY
};
