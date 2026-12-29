// Direct typed behavior from complete pinned Oracle/XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[Instruction::Mill(
            PlayerSet::Targeted,
            MillAmount::HalfLibraryRoundedUp,
        )],
    ),
    extras: &CardExtras {
        sneak_costs: &[ManaCost::with_symbols(1, &[ChoiceColor::Blue])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
