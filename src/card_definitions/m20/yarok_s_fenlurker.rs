pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::enters(&[Instruction::ChooseObjects {
        kind: EffectChoiceKind::ExileFromHand,
        players: PlayerSet::Opponent,
        filter: SacrificeFilter::ANY,
        amount: AmountValue::Fixed(1),
        optional_skip: None,
    }])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Black])),
        &[Instruction::grow(Subject::Source, 1, 1)],
    )],
    ..CardRules::EMPTY
};
