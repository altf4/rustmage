pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Noncreature,
            ordinal: None,
        },
        &[
            Instruction::Untap(Subject::Source),
            Instruction::ChooseGrantKeywords {
                subject: Subject::Source,
                choices: &[
                    Keywords::PROTECTION_WHITE,
                    Keywords::PROTECTION_BLUE,
                    Keywords::PROTECTION_BLACK,
                    Keywords::PROTECTION_RED,
                    Keywords::PROTECTION_GREEN,
                ],
            },
        ],
    )],
    ..CardRules::EMPTY
};
