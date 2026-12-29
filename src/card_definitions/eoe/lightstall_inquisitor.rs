pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility::enters(&[Instruction::ChooseObjects {
        kind: EffectChoiceKind::ExileFromHandWithPlaySurcharge(printed_nonzero!(1)),
        players: PlayerSet::Opponent,
        filter: SacrificeFilter::ANY,
        amount: AmountValue::Fixed(1),
        optional_skip: None,
    }])],
    ..CardRules::EMPTY
};
