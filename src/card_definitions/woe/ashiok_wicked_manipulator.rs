// Pinned Oracle/XMage behavior.
const fn loyalty(amount: i32) -> ActivationCost {
    ActivationCost {
        loyalty: Some(amount),
        ..ActivationCost::ZERO
    }
}
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ReplaceLifePaymentWithLibraryExile],
    }],
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                loyalty(1),
                &[Instruction::SelectLibrary(LibrarySelectionEffect {
                    spec: LibrarySelectionSpec {
                        count: LibrarySelectionCount::Fixed(1),
                        filter: LibrarySelectionFilter::Any,
                        optional: false,
                        reveal: false,
                        remainder: LibraryRemainder::Hand,
                    },
                    look: LibraryLook::Fixed(2),
                    destination: LibraryPickDestination::Exile,
                    public: false,
                    maximum_mana_value: None,
                })],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                loyalty(-2),
                &[Instruction::create_tokens(Card(5478), 2)],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                loyalty(-7),
                one(TargetRule::PLAYER),
                &[Instruction::ExileTopLibrary {
                    players: PlayerSet::Targeted,
                    amount: AmountValue::Stat(StatValue::TotalManaValue(CountFilter::exile(
                        CastRelation::You,
                        0,
                    ))),
                    result: LibraryExile::Only,
                }],
            )
        },
    ],
    ..CardRules::EMPTY
};
