const TAP: ActivatedAbility = ActivatedAbility::TAP_BLUE;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        TAP,
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(ManaCost::with_symbols(
                    3,
                    &[ChoiceColor::Blue, ChoiceColor::Black, ChoiceColor::Black],
                ))
            },
            program: &[
                Instruction::mill(PlayerSet::Controller, 4),
                Instruction::ChooseGraveyardCreatureReturnTapped,
            ],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
