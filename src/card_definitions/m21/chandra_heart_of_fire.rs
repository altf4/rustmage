const LOYALTY: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[])
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::loyalty(1),
            program: &[
                Instruction::discard_hand(PlayerSet::Controller),
                Instruction::exile_and_play_this_turn(3),
            ],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(1),
            targets: one(TargetRule::Any),
            program: &[Instruction::damage(2)],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-9),
            program: &[
                Instruction::SearchLibraryAndGraveyardToExile(SearchFilter::KindsSharingColors {
                    kinds: INSTANT_OR_SORCERY,
                    colors: colors::RED,
                }),
                Instruction::GrantExiled(ExileGrant::cast(ExileWindow::ThisTurn)),
                Instruction::AddMana(ManaProduction::colored(ChoiceColor::Red, 6)),
            ],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};
