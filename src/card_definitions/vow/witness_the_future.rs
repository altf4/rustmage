pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Player {
                opponent_only: false,
            }),
            TargetSpec {
                min: 0,
                max: 4,
                rule: TargetRule::Grouped {
                    base: &TargetRule::Object {
                        zone: TargetZone::Graveyard,
                        kinds: 0,
                        relation: -1,
                        other: false,
                        nonland: false,
                        tapped: false,
                        min_mana: 0,
                        max_mana: u32::MAX,
                    },
                    constraint: TargetGroupConstraint::GraveyardOwnerOfPlayerGroup(0),
                },
            },
        ]),
        &[
            Instruction::ShuffleGraveyardTargetsIntoPlayerLibrary {
                player_group: 0,
                cards_group: 1,
            },
            Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
                LibraryLook::Fixed(4),
                LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Any,
                    optional: false,
                    reveal: false,
                    remainder: LibraryRemainder::BottomRandom,
                },
            )),
        ],
    ),
    ..CardRules::EMPTY
};
