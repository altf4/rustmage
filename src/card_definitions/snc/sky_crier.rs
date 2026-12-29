pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING.union(Keywords::LIFELINK),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::White])),
        one(TargetRule::OPPONENT),
        &[Instruction::Draw(PlayerSet::Each, AmountValue::Fixed(1))],
    )],
    ..CardRules::EMPTY
};
