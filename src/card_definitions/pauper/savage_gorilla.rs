pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(ManaCost::with_symbols(
            0,
            &[ChoiceColor::Blue, ChoiceColor::Black],
        ))
        .with_self_sacrifice(),
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, -3, -3),
            Instruction::draw(1),
        ],
    )],
    ..CardRules::EMPTY
};
