pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::ChooseObjects {
            kind: EffectChoiceKind::Discard,
            players: PlayerSet::Controller,
            filter: SacrificeFilter::LAND,
            amount: AmountValue::Fixed(1),
            optional_skip: Some(1),
        },
        Instruction::create_tokens(Card::from_catalogue_id(5412), 1),
    ])],
    ..CardRules::EMPTY
};
