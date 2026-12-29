pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(ManaCost::WHITE),
        one(TargetRule::CREATURE),
        &[
            Instruction::PhyrexianActivationCost(ChoiceColor::White),
            Instruction::Tap(Subject::Targets),
        ],
    )],
    ..CardRules::EMPTY
};
