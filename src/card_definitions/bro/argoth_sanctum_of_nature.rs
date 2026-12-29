pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_GREEN,
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    tap: true,
                    ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Green; 2]))
                },
                &[
                    Instruction::create_tokens(Card(5414), 1),
                    Instruction::mill(PlayerSet::Controller, 3),
                ],
            )
        },
    ],
    entry: EntryTapped::UnlessControlsLegendaryCreatureOfColor(ChoiceColor::Green),
    ..CardRules::EMPTY
};
