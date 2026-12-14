pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::Draw(PlayerSet::Controller, 2),
                Instruction::Discard(PlayerSet::Controller, 1),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::AnyOf(&[
                    CastFilter::InstantSorcery,
                    CastFilter::Subtype("Wizard"),
                ]),
                ordinal: None,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayIfSourceOnBattlefield { skip: 4 },
                Instruction::May { skip: 2 },
                Instruction::SetBaseStats {
                    subject: Subject::Source,
                    power: Some(4),
                    toughness: Some(1),
                },
                Instruction::Skip(1),
                Instruction::SetBaseStats {
                    subject: Subject::Source,
                    power: Some(1),
                    toughness: Some(4),
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};
