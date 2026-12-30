pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::attacks(&[Instruction::AddCombatRed(
        AmountValue::Fixed(1),
    )])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(3)),
        &[Instruction::damage_players(PlayerSet::Opponent, 1)],
    )],
    keywords: Keywords::MENACE,
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(2, &[ChoiceColor::Black])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
