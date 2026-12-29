pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Red]))
        },
        one(TargetRule::OPPONENT),
        &[Instruction::damage_amount(AmountValue::Stat(
            StatValue::CountUnion(&[
                CountFilter {
                    subtype: Some("Wolf"),
                    ..CountFilter::controlled(0)
                },
                CountFilter {
                    subtype: Some("Werewolf"),
                    ..CountFilter::controlled(0)
                },
            ]),
        ))],
    )],
    ..CardRules::EMPTY
};
