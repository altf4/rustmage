pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::AnyOf(&[
                CastFilter::CreatureSubtype("Bird"),
                CastFilter::CreatureSubtype("Beast"),
            ]),
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::May { skip: 1 },
            Instruction::CopyCapturedSpell {
                count: SpellCopyCount::Fixed(1),
                retarget: false,
                modification: CapturedSpellModification::AddType(
                    rustmage_core::PermanentType::Artifact,
                ),
            },
        ],
    }],
    ..CardRules::EMPTY
};
