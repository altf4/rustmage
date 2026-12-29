pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::dies(&[Instruction::draw(1)])],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Black]))
            },
            one(TargetRule::PLAYER),
            &[Instruction::discard_from(
                PlayerSet::Targeted,
                AmountValue::Fixed(1),
            )],
        )
    }],
    ..CardRules::EMPTY
};
