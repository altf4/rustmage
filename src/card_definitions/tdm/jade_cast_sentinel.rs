pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 5),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(generic(2)),
        one(TargetRule::graveyard(0, TargetRelation::Any)),
        &[Instruction::PutTargetsInLibrary(LibraryPosition::Bottom)],
    )],
    keywords: Keywords::REACH,
    ..CardRules::EMPTY
};
