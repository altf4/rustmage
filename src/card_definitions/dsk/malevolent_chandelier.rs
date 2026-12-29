pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(generic(2)),
            one(TargetRule::graveyard(0, TargetRelation::Any)),
            &[Instruction::PutTargetsInLibrary(LibraryPosition::Bottom)],
        )
    }],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
