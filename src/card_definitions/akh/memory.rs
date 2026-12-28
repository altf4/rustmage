pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ShuffleHandsAndGraveyardsThenDraw(7)],
    ),
    extras: &CardExtras {
        aftermath: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
