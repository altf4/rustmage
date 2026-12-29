pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 2),
    activated: &[ActivatedAbility::tap(&[
        Instruction::draw(1),
        Instruction::ChooseObjects {
            kind: EffectChoiceKind::ExileFromHandLinkedFaceDownLook,
            players: PlayerSet::Controller,
            filter: SacrificeFilter {
                tokens: Some(false),
                ..SacrificeFilter::ANY
            },
            amount: AmountValue::Fixed(1),
            optional_skip: None,
        },
        Instruction::may_pay(
            &[ResolutionCost::mana(ManaCost::with_symbols(
                4,
                &[ChoiceColor::Blue; 2],
            ))],
            1,
        ),
        Instruction::TransformSource,
    ])],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
