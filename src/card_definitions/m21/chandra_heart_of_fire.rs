pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[
                Instruction::discard_hand(PlayerSet::Controller),
                Instruction::exile_and_play_this_turn(3),
            ],
        ),
        ActivatedAbility::loyalty(1, one(TargetRule::Any), &[Instruction::damage(2)]),
        ActivatedAbility::loyalty(
            -9,
            TargetPlan::NONE,
            &[
                Instruction::SearchLibraryAndGraveyardToExile(SearchFilter::KindsSharingColors {
                    kinds: INSTANT_OR_SORCERY,
                    colors: colors::RED,
                }),
                Instruction::GrantExiled(ExileGrant::cast(ExileWindow::ThisTurn)),
                Instruction::AddMana(ManaProduction::colored(ChoiceColor::Red, 6)),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
