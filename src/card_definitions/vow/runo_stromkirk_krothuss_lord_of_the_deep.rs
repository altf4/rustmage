pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::up_to(1, TargetRule::in_your_graveyard(CREATURE_KIND)),
            program: &[Instruction::TopLibrary],
        },
        TriggeredAbility {
            condition: TriggerCondition::YOUR_UPKEEP,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::LookAtLibraryTops(PlayerSet::Controller),
                Instruction::may_if(OptionalCondition::LibraryNotEmpty, 1),
                Instruction::RevealTopTransformSourceIf(LibrarySelectionFilter::AllOf(&[
                    LibrarySelectionFilter::Kinds(CREATURE_KIND),
                    LibrarySelectionFilter::ManaValueAtLeast(6),
                ])),
            ],
        },
    ],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
