pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::REACH,
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::with_symbols(
                1,
                &[ChoiceColor::Blue, ChoiceColor::Green],
            )),
            one(TargetRule::OTHER_CREATURE_YOU_CONTROL),
            &[Instruction::BlinkImmediately {
                counter: Some((CounterKind::PlusOne, 1)),
                tapped: false,
            }],
        )
    }],
    ..CardRules::EMPTY
};
