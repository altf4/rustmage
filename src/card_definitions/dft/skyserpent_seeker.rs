// Reveal through the second land; randomize only the nonland remainder actually revealed.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING.union(Keywords::DEATHTOUCH),
    activated: &[ActivatedAbility {
        exhaust: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(generic(4)),
            &[
                Instruction::SelectLibrary(LibrarySelectionEffect {
                    spec: LibrarySelectionSpec {
                        count: LibrarySelectionCount::All,
                        filter: LibrarySelectionFilter::Kinds(LAND_KIND),
                        optional: false,
                        reveal: true,
                        remainder: LibraryRemainder::BottomRandom,
                    },
                    look: LibraryLook::UntilKindsCount {
                        kinds: LAND_KIND,
                        count: 2,
                    },
                    destination: LibraryPickDestination::BattlefieldTapped,
                    public: true,
                    maximum_mana_value: None,
                }),
                Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            ],
        )
    }],
    extras: &CardExtras {
        exhaust_mask: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
