pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Green]))
            },
            &[Instruction::create_tokens(Card::from_catalogue_id(5487), 1)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Green]))
            },
            &[Instruction::CreateSizedToken {
                token: Card::from_catalogue_id(17851),
                size: AmountValue::Stat(StatValue::Count(CountFilter::controlled(CREATURE_KIND))),
            }],
        ),
    ],
    ..CardRules::EMPTY
};
