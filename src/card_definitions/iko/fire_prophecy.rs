pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::damage(3),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::BottomHand,
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(1),
                optional_skip: Some(1),
                filter: SacrificeFilter::ANY,
            },
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
