pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(8)),
        &[Instruction::affect_group(
            BattlefieldGroup::YOUR_CREATURES,
            BattlefieldGroupEffect::Modify {
                power: 2,
                toughness: 0,
                amount: AmountValue::Fixed(1),
                keywords: Keywords::MENACE,
            },
        )],
    )],
    ..CardRules::EMPTY
};
