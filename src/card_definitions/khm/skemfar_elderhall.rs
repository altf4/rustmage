pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::TAP_GREEN,
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost {
                    tap: true,
                    sacrifice: true,
                    ..ActivationCost::mana(ManaCost::with_symbols(
                        2,
                        &[ChoiceColor::Black, ChoiceColor::Black, ChoiceColor::Green],
                    ))
                },
                TargetPlan::up_to(1, TargetRule::OPPOSING_CREATURE),
                &[
                    Instruction::grow(Subject::Targets, -2, -2),
                    Instruction::create_tokens(Card::from_catalogue_id(5310), 2),
                ],
            )
        },
    ],
    ..CardRules::EMPTY
};
