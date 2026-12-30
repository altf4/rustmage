pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(1)),
            &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::Combination {
                    mask: colors::ALL,
                    amount: 2,
                },
                quality: &ManaQuality::restricted(
                    ManaRestriction::SubtypeSpellOrBattlefieldActivation("Dragon"),
                ),
            })],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::RED).with_self_sacrifice(),
            &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
                LibraryLook::Fixed(7),
                LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Subtype("Dragon"),
                    optional: true,
                    reveal: true,
                    remainder: LibraryRemainder::BottomRandom,
                },
            ))],
        ),
    ],

    ..CardRules::EMPTY
};
