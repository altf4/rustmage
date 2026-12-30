const LAND: SacrificeFilter = SacrificeFilter::LAND;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility::enters(&[Instruction::ChooseObjects {
        kind: EffectChoiceKind::ReturnUpToPermanentsToHand { maximum: 2 },
        players: PlayerSet::Controller,
        filter: LAND,
        amount: AmountValue::Fixed(0),
        optional_skip: None,
    }])],
    ..CardRules::EMPTY
};
