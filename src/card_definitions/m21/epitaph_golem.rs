pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(generic(2)),
        one(TargetRule::in_your_graveyard(0)),
        &[Instruction::PutTargetsInLibrary(LibraryPosition::Bottom)],
    )],
    ..CardRules::EMPTY
};
