pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White])),
            &[Instruction::PreventNextSourceDamageToController {
                color: Some(ChoiceColor::Black),
            }],
        ),
        ActivatedAbility::cycling(generic(2)),
    ],
    ..CardRules::EMPTY
};
