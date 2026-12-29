const VICTIM: TargetSpec = TargetSpec::one(TargetRule::opposing_permanent(
    CREATURE_KIND | ENCHANTMENT_KIND,
));
const ANCHOR: TargetSpec = TargetSpec::one(TargetRule::your_permanent(ENCHANTMENT_KIND));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
                LibraryLook::Fixed(4),
                LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Kinds(ENCHANTMENT_KIND),
                    optional: true,
                    reveal: true,
                    remainder: LibraryRemainder::BottomRandom,
                },
            ))],
        ),
        ActivatedAbility::loyalty(
            -3,
            TargetPlan::Groups(&[VICTIM, ANCHOR]),
            &[Instruction::ExileTargetUntilSecondTargetLeaves],
        ),
        ActivatedAbility::loyalty(
            -7,
            TargetPlan::NONE,
            &[Instruction::ReturnOwnedGraveyardPermanentsOfKinds(
                ENCHANTMENT_KIND,
            )],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
