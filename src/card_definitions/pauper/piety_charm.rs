pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy target Aura attached to a creature.",
            targets: one(TargetRule::Filtered {
                base: &object(32),
                predicate: &TargetPredicate::AuraAttachedToCreature,
            }),
            program: &[Instruction::Destroy],
        },
        SpellMode {
            text: "Target Soldier creature gets +2/+2 until end of turn.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::Subtype("Soldier"),
            }),
            program: &[Instruction::Grow {
                subject: Subject::Targets,
                power: 2,
                toughness: 2,
            }],
        },
        SpellMode {
            text: "Creatures you control gain vigilance until end of turn.",
            targets: TargetPlan::NONE,
            program: &[Instruction::GrantCreatures {
                filter: CreatureFilter {
                    relation: 0,
                    other: false,
                    subtype: None,
                    keyword: Keywords::NONE,
                    attacking: false,
                    tokens: None,
                    artifact: false,
                },
                keywords: Keywords::VIGILANCE,
            }],
        },
    ]),
    ..CardRules::EMPTY
};
