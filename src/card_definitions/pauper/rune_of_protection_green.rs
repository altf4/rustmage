pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::WHITE),
            &[Instruction::PreventNextSourceDamageToController {
                color: Some(ChoiceColor::Green),
            }],
        ),
        ActivatedAbility::cycling(generic(2)),
    ],
    ..CardRules::EMPTY
};
