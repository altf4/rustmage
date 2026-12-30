pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[
            Instruction::ExileNonlandFromRevealedHandOrGraveyard,
            Instruction::GrantExiled(ExileGrant {
                payment: ExilePayment::AnyColor,
                ..ExileGrant::cast(ExileWindow::WhileExiled)
            }),
        ],
    ),
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(
                0,
                &[
                    ChoiceColor::Blue,
                    ChoiceColor::Black,
                    ChoiceColor::Black,
                    ChoiceColor::Black,
                ],
            ),
            ManaCost::with_symbols(
                0,
                &[
                    ChoiceColor::Blue,
                    ChoiceColor::Blue,
                    ChoiceColor::Black,
                    ChoiceColor::Black,
                ],
            ),
            ManaCost::with_symbols(
                0,
                &[
                    ChoiceColor::Blue,
                    ChoiceColor::Blue,
                    ChoiceColor::Blue,
                    ChoiceColor::Black,
                ],
            ),
            ManaCost::with_symbols(0, &[ChoiceColor::Blue; 4]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
