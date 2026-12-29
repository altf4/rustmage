pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Blue]))
        },
        one(TargetRule::PLAYER),
        &[
            Instruction::mill(PlayerSet::Targeted, 3),
            Instruction::draw(1),
        ],
    )],
    ..CardRules::EMPTY
};
