pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::dies(&[
        Instruction::MayPayMana {
            cost: ManaCost::with_symbols(0, &[ChoiceColor::White]),
            skip: 1,
        },
        Instruction::draw(1),
    ])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            sacrifice: true,
            ..ActivationCost::mana(generic(1))
        },
        &[Instruction::create_tokens(Card(15266), 1)],
    )],
    ..CardRules::EMPTY
};
