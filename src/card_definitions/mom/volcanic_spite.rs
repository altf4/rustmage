// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            object(1 | 64),
            TargetRule::Filtered {
                base: &object(0),
                predicate: &TargetPredicate::Kinds(256),
            },
        ])),
        &[
            Instruction::damage(3),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::BottomHand,
                players: PlayerSet::Controller,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::Fixed(1),
                optional_skip: Some(1),
            },
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
