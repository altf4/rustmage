pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1 | 64)),
        &[
            Instruction::DamageRememberPermanents(4),
            Instruction::IfDealtDamageToPermanentWithoutColor {
                color: ChoiceColor::Red,
                skip: 1,
            },
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::Sacrifice,
                players: PlayerSet::Controller,
                amount: 1,
                optional_skip: None,
                filter: SacrificeFilter::LAND,
            },
        ],
    ),
    ..CardRules::EMPTY
};
