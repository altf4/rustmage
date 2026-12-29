pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::DOUBLE_STRIKE,
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::ChooseObjects {
            kind: EffectChoiceKind::TapAnyUntappedPermanents,
            players: PlayerSet::Controller,
            filter: SacrificeFilter::CREATURE,
            amount: AmountValue::Fixed(0),
            optional_skip: None,
        },
        Instruction::Grow {
            subject: Subject::Source,
            amount: AmountValue::RememberedCount,
            power: 1,
            toughness: 1,
        },
    ])],
    ..CardRules::EMPTY
};
