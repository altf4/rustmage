pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(
                0,
                &[
                    ChoiceColor::Blue,
                    ChoiceColor::Red,
                    ChoiceColor::Red,
                    ChoiceColor::Red,
                ],
            ),
            ManaCost::with_symbols(
                0,
                &[
                    ChoiceColor::Blue,
                    ChoiceColor::Blue,
                    ChoiceColor::Red,
                    ChoiceColor::Red,
                ],
            ),
            ManaCost::with_symbols(
                0,
                &[
                    ChoiceColor::Blue,
                    ChoiceColor::Blue,
                    ChoiceColor::Blue,
                    ChoiceColor::Red,
                ],
            ),
            ManaCost::with_symbols(0, &[ChoiceColor::Blue; 4]),
        ],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersOrAttacks,
        &Instruction::may_discard_to_draw(1, 1),
    )],
    ..CardRules::EMPTY
};
