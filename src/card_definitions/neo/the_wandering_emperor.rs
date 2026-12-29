pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::FLASH,
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SourceEntryTurnLoyaltyAtInstantSpeed],
    }],
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::loyalty(1),
                TargetPlan::up_to(1, TargetRule::CREATURE),
                &[
                    Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
                    Instruction::GrantKeywords {
                        subject: Subject::Targets,
                        keywords: Keywords::FIRST_STRIKE,
                    },
                ],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-1),
                &[Instruction::create_tokens(Card::from_catalogue_id(7493), 1)],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::loyalty(-2),
                one(TargetRule::Object(ObjectTarget {
                    kinds: CREATURE_KIND,
                    tapped: true,
                    ..ObjectTarget::ANY
                })),
                &[Instruction::EXILE, Instruction::gain_life(2)],
            )
        },
    ],
    ..CardRules::EMPTY
};
