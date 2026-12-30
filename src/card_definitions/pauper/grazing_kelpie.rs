pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::PERSIST],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            alternatives: &[ManaCost::BLUE],
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::GREEN)
        },
        one(TargetRule::graveyard(0, TargetRelation::Any)),
        &[Instruction::PutTargetsInLibrary(LibraryPosition::Bottom)],
    )],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(3, &[ChoiceColor::Blue])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
