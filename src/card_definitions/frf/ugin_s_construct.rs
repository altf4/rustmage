pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[TriggeredAbility::enters(&[Instruction::ChooseObjects {
        kind: EffectChoiceKind::SacrificeColorsAndCount(colors::ALL),
        players: PlayerSet::Controller,
        filter: SacrificeFilter::ANY,
        amount: AmountValue::Fixed(1),
        optional_skip: None,
    }])],
    ..CardRules::EMPTY
};
