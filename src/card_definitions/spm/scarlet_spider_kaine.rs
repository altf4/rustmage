// Oracle and pinned XMage evidence are recorded in the paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::ChooseObjects {
            kind: EffectChoiceKind::Discard,
            players: PlayerSet::Controller,
            filter: SacrificeFilter::ANY,
            amount: AmountValue::Fixed(1),
            optional_skip: Some(1),
        },
        Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
    ])],
    extras: &CardExtras {
        mayhem_cost: Some(ManaCost::with_symbols(0, &[ChoiceColor::Black])),
        mayhem_cost_alternatives: &[ManaCost::with_symbols(0, &[ChoiceColor::Red])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
