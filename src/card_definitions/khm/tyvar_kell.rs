pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::tap_mana(
            ManaRecipients::ControlledSubtype("Elf"),
            ManaProduction::colored(ChoiceColor::Black, 1),
        )],
    }],
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::loyalty(1),
                TargetPlan::up_to(
                    1,
                    TargetRule::Filtered {
                        base: &TargetRule::PERMANENT,
                        predicate: &TargetPredicate::Subtype("Elf"),
                    },
                ),
                &[
                    Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
                    Instruction::Untap(Subject::Targets),
                    Instruction::GrantKeywords {
                        subject: Subject::Targets,
                        keywords: Keywords::DEATHTOUCH,
                    },
                ],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(0),
                &[Instruction::create_tokens(Card::from_catalogue_id(5310), 1)],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-6),
                &[Instruction::CreateEmblem(Card::from_catalogue_id(9307))],
            )
        },
    ],
    ..CardRules::EMPTY
};
