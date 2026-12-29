pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::draw(3),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::HandToTop,
                players: PlayerSet::Controller,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::Fixed(2),
                optional_skip: None,
            },
        ]),
        TriggeredAbility::dies(&[
            Instruction::ShuffleDepartedSourceIntoOwnerLibrary,
            Instruction::scry(2),
        ]),
    ],
    ..CardRules::EMPTY
};
