pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::YOUR_CREATURES,
            predicates: &[TargetPredicate::Legendary],
            effect: BattlefieldGroupEffect::Modify {
                power: 1,
                toughness: 0,
                amount: AmountValue::Fixed(1),
                keywords: Keywords::INDESTRUCTIBLE,
            },
        }],
    )],
    ..CardRules::EMPTY
};
