pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(ManaCost::GREEN),
            one(TargetRule::CREATURE),
            &[Instruction::grow(Subject::Targets, 1, 1)],
        ),
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(ManaCost::BLUE),
            one(TargetRule::YOUR_CREATURE),
            &[Instruction::PutTargetsInLibrary(LibraryPosition::TOP)],
        ),
    ],
    ..CardRules::EMPTY
};
