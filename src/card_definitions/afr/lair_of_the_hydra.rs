pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::IfOtherLandsAtLeast(2),
    activated: &[
        ActivatedAbility::TAP_GREEN,
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Green])),
            &[
                Instruction::ActivationXWithMinimum {
                    symbols: 1,
                    minimum: 1,
                },
                Instruction::AnimateSourceColoredWithBase {
                    spec: &AnimationSpec {
                        artifact: false,
                        creature_types: AnimationCreatureTypes::Additional(&["Hydra"]),
                        base: None,
                        keywords: Keywords::NONE,
                        duration: AnimationDuration::EndOfTurn,
                    },
                    colors: colors::GREEN,
                    value: AmountValue::ChosenX,
                },
            ],
        ),
    ],
    ..CardRules::EMPTY
};
