const ABILITY: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::TAP,
            program: &[Instruction::AddMana(ManaProduction::Choice {
                mask: colors::BLACK | colors::GREEN,
                amount: 1,
            })],
            ..ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                alternatives: &[
                    ManaCost::with_symbols(
                        0,
                        &[
                            ChoiceColor::Black,
                            ChoiceColor::Black,
                            ChoiceColor::Black,
                            ChoiceColor::Green,
                        ],
                    ),
                    ManaCost::with_symbols(
                        0,
                        &[
                            ChoiceColor::Black,
                            ChoiceColor::Black,
                            ChoiceColor::Green,
                            ChoiceColor::Green,
                        ],
                    ),
                    ManaCost::with_symbols(
                        0,
                        &[
                            ChoiceColor::Black,
                            ChoiceColor::Green,
                            ChoiceColor::Green,
                            ChoiceColor::Green,
                        ],
                    ),
                    ManaCost::with_symbols(0, &[ChoiceColor::Green; 4]),
                ],
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Black; 4]))
            },
            program: &[Instruction::draw(2)],
            ..ABILITY
        },
    ],
    ..CardRules::EMPTY
};
