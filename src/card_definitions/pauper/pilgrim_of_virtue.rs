pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::PROTECTION_BLACK,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::WHITE).with_self_sacrifice(),
        &[Instruction::PreventNextSourceDamageToAll {
            color: ChoiceColor::Black,
        }],
    )],
    ..CardRules::EMPTY
};
