// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::exile_for_play(
            AmountValue::Fixed(2),
            ExileWindow::UntilNextEndStep,
        )],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card::from_catalogue_id(3310)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
