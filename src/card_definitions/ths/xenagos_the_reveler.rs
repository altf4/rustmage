pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::add_mana(
                ManaUnit::Split(ChoiceColor::Red, ChoiceColor::Green),
                AmountValue::Stat(StatValue::Count(CountFilter::controlled(CREATURE_KIND))),
            )],
        ),
        ActivatedAbility::loyalty(
            0,
            TargetPlan::NONE,
            &[Instruction::create_tokens(
                Card::from_catalogue_id(19576),
                1,
            )],
        ),
        ActivatedAbility::loyalty(
            -6,
            TargetPlan::NONE,
            &[
                Instruction::ExileTopLibrary {
                    players: PlayerSet::Controller,
                    amount: AmountValue::Fixed(7),
                    result: LibraryExile::Remember,
                },
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::DeployAnyRememberedExiles {
                        kinds: CREATURE_KIND | LAND_KIND,
                    },
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter::ANY,
                    amount: AmountValue::Fixed(0),
                    optional_skip: None,
                },
            ],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
