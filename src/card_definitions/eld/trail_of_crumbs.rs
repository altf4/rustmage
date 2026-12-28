pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card::from_catalogue_id(5246), 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Sacrificed {
                filter: SacrificeFilter {
                    kinds: 0,
                    keywords: Keywords::NONE,
                    nonland: false,
                    source_only: false,
                    other: false,
                    subtype: Some("Food"),
                    tokens: None,
                    artifact_enchantment_or_token: false,
                },
                own_turn: false,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayPayMana {
                    cost: generic(1),
                    skip: 1,
                },
                Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
                    LibraryLook::Fixed(2),
                    LibrarySelectionSpec {
                        count: LibrarySelectionCount::Fixed(1),
                        filter: LibrarySelectionFilter::Permanent,
                        optional: true,
                        reveal: true,
                        remainder: LibraryRemainder::BottomAny,
                    },
                )),
            ],
        },
    ],
    ..CardRules::EMPTY
};
