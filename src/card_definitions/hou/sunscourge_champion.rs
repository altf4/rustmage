pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::GainLife(
        PlayerSet::Controller,
        AmountValue::SourcePower,
    )])],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::DISCARD),
                exile_self: true,
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::White; 2]))
            },
            &[Instruction::CreateEternalizedSourceCopy],
        )
    }],
    ..CardRules::EMPTY
};
