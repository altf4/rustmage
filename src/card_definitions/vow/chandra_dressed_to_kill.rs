pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::up_to(
                1,
                TargetRule::Union(&[TargetRule::PLAYER, TargetRule::PLANESWALKER]),
            ),
            &[
                Instruction::AddMana(ManaProduction::colored(ChoiceColor::Red, 1)),
                Instruction::damage(1),
            ],
        ),
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::ExileTopLibrary {
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(1),
                result: LibraryExile::Grant(ExileGrant {
                    access: ExileAccess::CastMatching(ExileCastColor::ExiledCard(ChoiceColor::Red)),
                    ..ExileGrant::cast(ExileWindow::ThisTurn)
                }),
            }],
        ),
        ActivatedAbility::loyalty(
            -7,
            TargetPlan::NONE,
            &[
                Instruction::ExileTopLibrary {
                    players: PlayerSet::Controller,
                    amount: AmountValue::Fixed(5),
                    result: LibraryExile::Grant(ExileGrant {
                        access: ExileAccess::CastMatching(ExileCastColor::Spell(ChoiceColor::Red)),
                        ..ExileGrant::cast(ExileWindow::ThisTurn)
                    }),
                },
                Instruction::CreateEmblem(Card::from_catalogue_id(7809)),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
