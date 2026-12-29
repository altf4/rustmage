// Complete frozen Oracle: choose an unused mode as the trigger is announced each turn.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Noncreature,
            ordinal: None,
        },
        &[Instruction::Modal {
            modes: &[
                SpellMode::untargeted(
                    "Solar Beam — The Vision gains double strike until end of turn.",
                    &[Instruction::GrantKeywords {
                        subject: Subject::Source,
                        keywords: Keywords::DOUBLE_STRIKE,
                    }],
                ),
                SpellMode::untargeted(
                    "Density Control — The Vision gains indestructible until end of turn.",
                    &[Instruction::GrantKeywords {
                        subject: Subject::Source,
                        keywords: Keywords::INDESTRUCTIBLE,
                    }],
                ),
                SpellMode::untargeted("Technopathy — Draw a card.", &[Instruction::draw(1)]),
            ],
            selection: ModeSelection::OncePerTurn,
        }],
    )],
    ..CardRules::EMPTY
};
