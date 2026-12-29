pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may(2),
        Instruction::Draw(PlayerSet::Controller, AmountValue::SourcePower),
        Instruction::discard(2),
    ])],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                exile_self: true,
                ..ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Blue; 2]))
            },
            &[Instruction::CreateEternalizedSourceCopy],
        )
    }],
    ..CardRules::EMPTY
};
