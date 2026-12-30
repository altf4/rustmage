pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(2)),
        &[Instruction::LookAtOpposingFaceDownCreaturesUntilEndOfTurn],
    )],
    extras: &CardExtras {
        disguise: Some(DisguiseSpec::fixed(generic(5))),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
