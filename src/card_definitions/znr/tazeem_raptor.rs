pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::enters(&[Instruction::ChooseObjects {
        kind: EffectChoiceKind::ReturnUpToPermanentsToHand { maximum: 1 },
        players: PlayerSet::Controller,
        filter: SacrificeFilter::LAND,
        amount: AmountValue::Fixed(0),
        optional_skip: None,
    }])],
    ..CardRules::EMPTY
};
