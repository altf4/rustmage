pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    keywords: Keywords::DEFENDER,
    activated: &[ActivatedAbility::tap(&[
        Instruction::PreventNextDamageToController(AmountValue::Fixed(1)),
    ])],
    ..CardRules::EMPTY
};
