// Direct typed behavior from the pinned Oracle and XMage sources.
const LOOK: LibrarySelectionEffect = LibrarySelectionEffect::to_hand(
    LibraryLook::Fixed(20),
    LibrarySelectionSpec {
        count: LibrarySelectionCount::Fixed(2),
        filter: LibrarySelectionFilter::Kinds(CREATURE_KIND),
        optional: true,
        reveal: true,
        remainder: LibraryRemainder::Shuffle,
    },
);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfBargained { skip: 2 },
            Instruction::SelectLibrary(LibrarySelectionEffect {
                destination: LibraryPickDestination::Battlefield,
                ..LOOK
            }),
            Instruction::Skip(1),
            Instruction::SelectLibrary(LOOK),
        ],
    ),
    extras: &CardExtras {
        bargain_reduction: Some(0),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
