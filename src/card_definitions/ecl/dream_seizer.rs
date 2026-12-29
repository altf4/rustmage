// Direct typed behavior from the pinned Oracle and complete XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::ChooseObjects {
            kind: EffectChoiceKind::BlightCost(1),
            players: PlayerSet::Controller,
            filter: SacrificeFilter::CREATURE,
            amount: AmountValue::Fixed(1),
            optional_skip: Some(1),
        },
        Instruction::discard_from(PlayerSet::Opponent, AmountValue::Fixed(1)),
    ])],
    ..CardRules::EMPTY
};
