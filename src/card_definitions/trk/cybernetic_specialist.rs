// Pinned Oracle and complete XMage class: entry surveil and a paid graveyard recycle.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::enters(&[Instruction::surveil(1)])],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(1))
        },
        one(TargetRule::in_your_graveyard(0)),
        &[Instruction::PutTargetsInLibrary(LibraryPosition::Bottom)],
    )],
    ..CardRules::EMPTY
};
