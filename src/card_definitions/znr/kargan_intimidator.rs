const MODE: ActivatedAbility = ActivatedAbility {
    once_per_turn: true,
    ..ActivatedAbility::untargeted(ActivationCost::mana(generic(1)), &[])
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SubtypeCannotBeBlockedBySubtype {
            attacker: "Warrior",
            blocker: "Coward",
        }],
    }],
    activated: &[
        ActivatedAbility {
            program: &[Instruction::grow(Subject::Source, 1, 1)],
            ..MODE
        },
        ActivatedAbility {
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::ChangeCreatureTypesUntilEndTurn {
                subject: Subject::Targets,
                types: &["Coward"],
                additional: false,
            }],
            ..MODE
        },
        ActivatedAbility {
            targets: one(TargetRule::Filtered {
                base: &TargetRule::PERMANENT,
                predicate: &TargetPredicate::Subtype("Warrior"),
            }),
            program: &[Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::TRAMPLE,
            }],
            ..MODE
        },
    ],
    ..CardRules::EMPTY
};
