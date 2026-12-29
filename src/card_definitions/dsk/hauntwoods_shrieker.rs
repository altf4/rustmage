// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::attacks(&[Instruction::ManifestDread])],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Green])),
        one(TargetRule::Filtered {
            base: &TargetRule::PERMANENT,
            predicate: &TargetPredicate::FaceDown,
        }),
        &[
            Instruction::RevealFaceDownTargetAndMayTurnUp,
            Instruction::TurnTargetFaceUp,
        ],
    )],
    ..CardRules::EMPTY
};
