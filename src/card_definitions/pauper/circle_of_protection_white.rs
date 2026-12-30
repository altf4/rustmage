pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(1)),
        &[Instruction::PreventNextSourceDamageToController {
            color: Some(ChoiceColor::White),
        }],
    )],
    ..CardRules::EMPTY
};
