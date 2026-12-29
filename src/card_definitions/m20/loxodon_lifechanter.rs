pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 6),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may(1),
        Instruction::SetPlayersLife {
            players: PlayerSet::Controller,
            value: ResolvedStatValue::Stat(StatValue::ControlledTotalCreatureToughness),
        },
    ])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::White])),
        &[Instruction::Grow {
            subject: Subject::Source,
            amount: AmountValue::Stat(StatValue::ControllerLife),
            power: 1,
            toughness: 1,
        }],
    )],
    ..CardRules::EMPTY
};
