pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 6),
    keywords: Keywords::DEFENDER,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::graveyard(0, TargetRelation::Any)),
        &[Instruction::PutTargetsInLibrary(LibraryPosition::Bottom)],
    )],
    ..CardRules::EMPTY
};
