pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::ChooseObjects {
            kind: EffectChoiceKind::ReturnToHandCountingOtherSubtype("Desert"),
            players: PlayerSet::Controller,
            filter: SacrificeFilter::LAND,
            amount: AmountValue::Fixed(1),
            optional_skip: None,
        },
        Instruction::IfAmountAtLeast {
            value: AmountValue::MovedCount,
            minimum: 1,
            skip: 1,
        },
        Instruction::surveil(1),
    ])],
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::colorless(2),
    )])],
    ..CardRules::EMPTY
};
