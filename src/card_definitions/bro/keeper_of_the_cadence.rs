pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(generic(3)),
        one(TargetRule::graveyard(
            ARTIFACT_KIND | INSTANT_OR_SORCERY,
            TargetRelation::Any,
        )),
        &[Instruction::PutTargetsInLibrary(LibraryPosition::Bottom)],
    )],
    ..CardRules::EMPTY
};
