// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::PowerDifferenceBoost,
            players: PlayerSet::Controller,
            filter: SacrificeFilter::CREATURE,
            amount: AmountValue::Fixed(2),
            optional_skip: None,
        }],
    ),
    ..CardRules::EMPTY
};
