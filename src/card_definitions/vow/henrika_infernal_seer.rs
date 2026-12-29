pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::FLYING.union(Keywords::DEATHTOUCH.union(Keywords::LIFELINK)),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black; 2])),
        &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::YOUR_CREATURES,
            predicates: &[TargetPredicate::AnyKeyword(
                Keywords::FLYING.union(Keywords::DEATHTOUCH.union(Keywords::LIFELINK)),
            )],
            effect: BattlefieldGroupEffect::Modify {
                power: 1,
                toughness: 0,
                amount: AmountValue::Fixed(1),
                keywords: Keywords::NONE,
            },
        }],
    )],
    ..CardRules::EMPTY
};
