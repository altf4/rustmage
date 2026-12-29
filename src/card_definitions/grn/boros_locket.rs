const ABILITY: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::TAP,
            program: &[Instruction::AddMana(ManaProduction::Choice {
                mask: colors::WHITE | colors::RED,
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
                            ChoiceColor::White,
                            ChoiceColor::Red,
                            ChoiceColor::Red,
                            ChoiceColor::Red,
                        ],
                    ),
                    ManaCost::with_symbols(
                        0,
                        &[
                            ChoiceColor::White,
                            ChoiceColor::White,
                            ChoiceColor::Red,
                            ChoiceColor::Red,
                        ],
                    ),
                    ManaCost::with_symbols(
                        0,
                        &[
                            ChoiceColor::White,
                            ChoiceColor::White,
                            ChoiceColor::White,
                            ChoiceColor::Red,
                        ],
                    ),
                    ManaCost::with_symbols(0, &[ChoiceColor::White; 4]),
                ],
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Red; 4]))
            },
            program: &[Instruction::draw(2)],
            ..ABILITY
        },
    ],
    ..CardRules::EMPTY
};
