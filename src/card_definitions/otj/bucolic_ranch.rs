const TAP: ActivatedAbility = ActivatedAbility::tap(&[]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility {
            program: &[Instruction::AddMana(ManaProduction::colorless(1))],
            ..TAP
        },
        ActivatedAbility {
            program: &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::any_color(1),
                quality: &ManaQuality::restricted(ManaRestriction::SpellSubtypeAny(&["Mount"])),
            })],
            ..TAP
        },
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(3))
            },
            program: &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
                LibraryLook::Fixed(1),
                LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Subtype("Mount"),
                    optional: true,
                    reveal: true,
                    remainder: LibraryRemainder::OptionalBottom,
                },
            ))],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
