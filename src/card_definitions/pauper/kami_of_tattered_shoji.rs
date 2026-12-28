pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::AnyOf(&[
                CastFilter::Subtype("Spirit"),
                CastFilter::Subtype("Arcane"),
            ]),
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::FLYING,
        }],
    }],
    ..CardRules::EMPTY
};
