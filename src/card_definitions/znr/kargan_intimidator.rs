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
            once_per_turn: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(generic(1)),
                &[Instruction::grow(Subject::Source, 1, 1)],
            )
        },
        ActivatedAbility {
            once_per_turn: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::mana(generic(1)),
                one(TargetRule::CREATURE),
                &[Instruction::ChangeCreatureTypesUntilEndTurn {
                    subject: Subject::Targets,
                    types: &["Coward"],
                    additional: false,
                }],
            )
        },
        ActivatedAbility {
            once_per_turn: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::mana(generic(1)),
                one(TargetRule::Filtered {
                    base: &TargetRule::PERMANENT,
                    predicate: &TargetPredicate::Subtype("Warrior"),
                }),
                &[Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::TRAMPLE,
                }],
            )
        },
    ],
    ..CardRules::EMPTY
};
