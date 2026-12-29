// Complete Oracle and pinned XMage implementation.
const fn loyalty(amount: i32) -> ActivationCost {
    ActivationCost {
        loyalty: Some(amount),
        ..ActivationCost::ZERO
    }
}
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(loyalty(1), &[Instruction::create_tokens(Card(5306), 1)])
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                loyalty(-2),
                one(TargetRule::Object(ObjectTarget {
                    kinds: CREATURE_KIND,
                    tapped: true,
                    ..ObjectTarget::ANY
                })),
                &[Instruction::damage(4)],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                loyalty(-8),
                &[Instruction::SelectLibrary(LibrarySelectionEffect {
                    spec: LibrarySelectionSpec {
                        count: LibrarySelectionCount::All,
                        filter: LibrarySelectionFilter::AllOf(&[
                            LibrarySelectionFilter::Kinds(PERMANENT_KINDS & !LAND_KIND),
                            LibrarySelectionFilter::ExcludingKinds(LAND_KIND),
                        ]),
                        optional: true,
                        reveal: false,
                        remainder: LibraryRemainder::Shuffle,
                    },
                    look: LibraryLook::Amount(AmountValue::Stat(StatValue::ControllerLife)),
                    destination: LibraryPickDestination::Battlefield,
                    public: false,
                    maximum_mana_value: Some(AmountValue::Fixed(3)),
                })],
            )
        },
    ],
    ..CardRules::EMPTY
};
