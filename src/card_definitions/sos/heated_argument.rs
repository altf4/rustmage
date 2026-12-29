// Whole-card typed Oracle behavior; complete XMage source pinned beside this file.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::damage(6),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ExileGraveyard,
                players: PlayerSet::Controller,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::Fixed(1),
                optional_skip: Some(1),
            },
            Instruction::DamageTargetController(2),
        ],
    ),
    ..CardRules::EMPTY
};
