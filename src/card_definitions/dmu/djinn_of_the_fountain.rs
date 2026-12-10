pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::InstantSorcery,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "This creature gets +1/+1 until end of turn.",
                targets: TargetPlan::NONE,
                program: &[Instruction::Grow {
                    subject: Subject::Source,
                    power: 1,
                    toughness: 1,
                }],
            },
            SpellMode {
                text: "Exile this creature. Return it to the battlefield under its owner's control at the beginning of the next end step.",
                targets: TargetPlan::NONE,
                program: &[Instruction::BlinkSourceUntilEndStep],
            },
            SpellMode {
                text: "Scry 1.",
                targets: TargetPlan::NONE,
                program: &[Instruction::Scry(1)],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
