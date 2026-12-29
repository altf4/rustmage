const GRANTED: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::enters(&[Instruction::SelectLibrary(
        LibrarySelectionEffect::to_hand(
            LibraryLook::Fixed(7),
            LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::AnyOf(&[
                    LibrarySelectionFilter::Subtype("Equipment"),
                    LibrarySelectionFilter::Subtype("Vehicle"),
                ]),
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::BottomRandom,
            },
        ),
    )])],
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::mana(generic(1)),
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::Equip(EquipMode::Standard)],
            sorcery: true,
            ..GRANTED
        },
        ActivatedAbility {
            program: &[Instruction::Crew { minimum: 1 }],
            ..GRANTED
        },
    ],
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::ControlledSubtypeActivation {
                subtype: "Equipment",
                ability: 0,
            }],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::ControlledSubtypeActivation {
                subtype: "Vehicle",
                ability: 1,
            }],
        },
    ],
    ..CardRules::EMPTY
};
